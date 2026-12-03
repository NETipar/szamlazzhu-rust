use std::error::Error as StdError;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::Arc;

use laravel::http::client::reqwest::Certificate;
use laravel::http::client::{Attachment, Client, Response};

use crate::error::Error;
use crate::request::{self, Request, Settings};
use crate::response::{self, InvoiceData, InvoiceResponse, ReceiptResponse, TaxpayerResponse};
use crate::session::Session;
use crate::store::{Store, Subject};
use crate::{
    Invoice, InvoiceLookup, InvoicePayment, ProformaLookup, Receipt, ReceiptEmail, ReceiptLookup,
    ResponseType, ReverseInvoice, ReverseReceipt, SzamlazzhuConfig,
};

/// The szamlazz.hu client, which handlers receive as `Inject<Szamlazzhu>`.
#[derive(Debug, Clone)]
pub struct Szamlazzhu {
    config: SzamlazzhuConfig,
    http: Client,
    session: Session,
    store: Store,
    headers: Headers,
    /// Why the certificate file of the settings cannot be used, when it cannot.
    certificate_failure: Option<Arc<dyn StdError + Send + Sync>>,
}

impl Szamlazzhu {
    /// Builds a client from the package's settings.
    ///
    /// When the settings name a certificate file that cannot be read, or that holds no
    /// certificate, every request of the client fails with [`Error::Certificate`].
    #[must_use]
    pub fn new(config: &SzamlazzhuConfig) -> Self {
        let mut http = Client::new().timeout(config.timeout).user_agent(concat!(
            env!("CARGO_PKG_NAME"),
            "/",
            env!("CARGO_PKG_VERSION")
        ));

        if !config.connect_timeout.is_zero() {
            http = http.connect_timeout(config.connect_timeout);
        }

        let mut certificate_failure = None;

        if let Some(path) = &config.certification_path {
            match certificate_authorities(path) {
                // The file takes the place of the built-in authorities, as a CA bundle does in
                // the PHP package.
                Ok(authorities) => {
                    http = http.configure_transport(move |transport| {
                        transport.tls_certs_only(authorities.clone())
                    });
                }
                Err(error) => certificate_failure = Some(Arc::from(error)),
            }
        }

        Self {
            config: config.clone(),
            http,
            session: Session::new(config),
            store: Store::new(config),
            headers: Headers::default(),
            certificate_failure,
        }
    }

    /// A copy of the client that sends a header of its own with every request. The header
    /// replaces one of the same name, the ones the client sends by itself included.
    ///
    /// A name or a value that HTTP cannot carry fails every request of the copy.
    #[must_use]
    pub fn with_header(&self, name: impl Into<String>, value: impl Into<String>) -> Self {
        let mut client = self.clone();

        client.headers.0.push((name.into(), value.into()));

        client
    }

    /// The address of the Számla Agent endpoint the client sends its API calls to.
    #[must_use]
    pub fn api_url(&self) -> &str {
        &self.config.api_url
    }

    /// Creates the document at szamlazz.hu: an invoice, or any other [kind](crate::InvoiceKind)
    /// szamlazz.hu creates like one.
    ///
    /// # Errors
    ///
    /// Fails when the document cannot be sent as it is, when szamlazz.hu cannot be reached, and
    /// when the Számla Agent refuses the request, which is an [`Error::Agent`] with its code
    /// and message.
    pub async fn generate_invoice(&self, invoice: &Invoice) -> Result<InvoiceResponse, Error> {
        let request = request::invoice(&self.settings(), invoice)?;
        let response = self.send(request, invoice.attachments()).await?;
        let form = self.config.response_type;
        let answer = InvoiceResponse::parse(&response, form, self.config.download_pdf);

        self.invoice_answer(&response, form, answer).await
    }

    /// Creates the reverse (storno) invoice of an invoice.
    ///
    /// # Errors
    ///
    /// Fails as [`generate_invoice`](Self::generate_invoice) does.
    pub async fn generate_reverse_invoice(
        &self,
        invoice: &ReverseInvoice,
    ) -> Result<InvoiceResponse, Error> {
        let request = request::reverse_invoice(&self.settings(), invoice)?;
        let response = self.send(request, &[]).await?;
        let form = self.config.response_type;
        let answer = InvoiceResponse::parse(&response, form, self.config.download_pdf);

        self.invoice_answer(&response, form, answer).await
    }

    /// Records payments on an invoice.
    ///
    /// # Errors
    ///
    /// Fails when the request holds more credit notes than szamlazz.hu takes, when szamlazz.hu
    /// cannot be reached, and when the Számla Agent refuses the request.
    pub async fn pay_invoice(&self, payment: &InvoicePayment) -> Result<InvoiceResponse, Error> {
        let request = request::payment(&self.settings(), payment)?;
        let response = self.send(request, &[]).await?;

        // The Számla Agent answers a payment with a text response, whatever the settings ask.
        let form = ResponseType::Text;
        let answer = InvoiceResponse::parse(&response, form, self.config.download_pdf);

        self.invoice_answer(&response, form, answer).await
    }

    /// Deletes a proforma invoice.
    ///
    /// # Errors
    ///
    /// Fails when szamlazz.hu cannot be reached, and when the Számla Agent refuses the request.
    pub async fn delete_proforma(&self, proforma: &ProformaLookup) -> Result<(), Error> {
        let request = request::proforma_deletion(&self.settings(), proforma)?;
        let response = self.send(request, &[]).await?;
        let answer = response::check_done(&response);

        self.store
            .answer(
                Subject::Proforma,
                ResponseType::Xml,
                &response,
                answer.is_err(),
            )
            .await;

        answer
    }

    /// Asks for the data of an invoice, as the XML szamlazz.hu describes it in, along with its
    /// PDF when `with_pdf` is set.
    ///
    /// # Errors
    ///
    /// Fails when the external identifier is empty, when szamlazz.hu cannot be reached, and
    /// when the Számla Agent refuses the request.
    pub async fn invoice_data(
        &self,
        invoice: &InvoiceLookup,
        with_pdf: bool,
    ) -> Result<InvoiceData, Error> {
        let request = request::invoice_data(&self.settings(), invoice, with_pdf)?;
        let response = self.send(request, &[]).await?;
        let answer = InvoiceData::parse(&response, with_pdf);

        self.store
            .answer(
                Subject::Invoice,
                ResponseType::Xml,
                &response,
                answer.is_err(),
            )
            .await;

        let answer = answer?;
        let stored = self.store.pdf(answer.invoice_number(), answer.pdf()).await;

        Ok(answer.stored_at(stored))
    }

    /// Asks for the PDF of an invoice.
    ///
    /// # Errors
    ///
    /// Fails as [`invoice_data`](Self::invoice_data) does.
    pub async fn invoice_pdf(&self, invoice: &InvoiceLookup) -> Result<InvoiceResponse, Error> {
        let request = request::invoice_pdf(&self.settings(), invoice)?;
        let response = self.send(request, &[]).await?;
        let form = self.config.response_type;
        let answer = InvoiceResponse::parse(&response, form, true);

        self.invoice_answer(&response, form, answer).await
    }

    /// Creates a receipt.
    ///
    /// # Errors
    ///
    /// Fails when the receipt holds more credit notes than szamlazz.hu takes, when szamlazz.hu
    /// cannot be reached, and when the Számla Agent refuses the request.
    pub async fn generate_receipt(&self, receipt: &Receipt) -> Result<ReceiptResponse, Error> {
        let request = request::receipt(&self.settings(), receipt)?;
        let response = self.send(request, &[]).await?;

        self.receipt_answer(&response).await
    }

    /// Creates the reverse (storno) receipt of a receipt.
    ///
    /// # Errors
    ///
    /// Fails when szamlazz.hu cannot be reached, and when the Számla Agent refuses the request.
    pub async fn generate_reverse_receipt(
        &self,
        receipt: &ReverseReceipt,
    ) -> Result<ReceiptResponse, Error> {
        let request = request::reverse_receipt(&self.settings(), receipt)?;
        let response = self.send(request, &[]).await?;

        self.receipt_answer(&response).await
    }

    /// Has szamlazz.hu email a receipt.
    ///
    /// # Errors
    ///
    /// Fails when szamlazz.hu cannot be reached, and when the Számla Agent refuses the request.
    pub async fn send_receipt(&self, email: &ReceiptEmail) -> Result<ReceiptResponse, Error> {
        let request = request::receipt_email(&self.settings(), email)?;
        let response = self.send(request, &[]).await?;

        self.receipt_answer(&response).await
    }

    /// Asks for the data of a receipt, along with its PDF when the `download_pdf` setting is
    /// on.
    ///
    /// # Errors
    ///
    /// Fails when szamlazz.hu cannot be reached, and when the Számla Agent refuses the request.
    pub async fn receipt_data(&self, receipt: &ReceiptLookup) -> Result<ReceiptResponse, Error> {
        let request = request::receipt_data(&self.settings(), receipt)?;
        let response = self.send(request, &[]).await?;

        self.receipt_answer(&response).await
    }

    /// Asks the tax authority's registry, through szamlazz.hu, about the taxpayer with the
    /// given tax number. The first eight characters identify the taxpayer.
    ///
    /// # Errors
    ///
    /// Fails when szamlazz.hu cannot be reached, and when the query is refused, which is an
    /// [`Error::TaxpayerQuery`].
    pub async fn taxpayer(&self, tax_number: &str) -> Result<TaxpayerResponse, Error> {
        let request = request::taxpayer(&self.settings(), tax_number)?;
        let response = self.send(request, &[]).await?;
        let answer = TaxpayerResponse::parse(&response);

        self.store
            .answer(
                Subject::Taxpayer,
                ResponseType::Xml,
                &response,
                answer.is_err(),
            )
            .await;

        answer
    }

    fn settings(&self) -> Settings<'_> {
        Settings {
            api_key: &self.config.api_key,
            download_pdf: self.config.download_pdf,
            response_version: self.config.response_type.code(),
            aggregator: &self.config.aggregator,
        }
    }

    /// Stores what the settings ask of the answer to an invoice request, and tells where its
    /// PDF went.
    async fn invoice_answer(
        &self,
        response: &Response,
        form: ResponseType,
        answer: Result<InvoiceResponse, Error>,
    ) -> Result<InvoiceResponse, Error> {
        self.store
            .answer(Subject::Invoice, form, response, answer.is_err())
            .await;

        let answer = answer?;

        if answer.notification_failed() {
            tracing::warn!(
                invoice_number = answer.invoice_number(),
                "szamlazz.hu created the invoice, but could not email it to the buyer"
            );
        }

        let stored = self.store.pdf(answer.invoice_number(), answer.pdf()).await;

        Ok(answer.stored_at(stored))
    }

    /// Reads the answer to a receipt request, stores what the settings ask of it, and tells
    /// where its PDF went.
    async fn receipt_answer(&self, response: &Response) -> Result<ReceiptResponse, Error> {
        let answer = ReceiptResponse::parse(response, self.config.download_pdf);

        // A receipt answer is an XML document in both response types.
        self.store
            .answer(
                Subject::Receipt,
                ResponseType::Xml,
                response,
                answer.is_err(),
            )
            .await;

        let answer = answer?;
        let stored = self.store.pdf(answer.receipt_number(), answer.pdf()).await;

        Ok(answer.stored_at(stored))
    }

    /// Posts a request document as the file of the form field the Számla Agent reads it from,
    /// along with the files attached to it, within the kept session.
    async fn send(&self, request: Request, attachments: &[Attachment]) -> Result<Response, Error> {
        let Request { field, xml } = request;

        if let (Some(path), Some(source)) =
            (&self.config.certification_path, &self.certificate_failure)
        {
            return Err(Error::Certificate {
                path: path.clone(),
                source: Arc::clone(source),
            });
        }

        tracing::debug!(
            request = field,
            attachments = attachments.len(),
            "Sending a request to the Számla Agent"
        );

        let mut request = self
            .http
            .post(&self.config.api_url)
            .header("charset", "UTF-8")
            .header("API", "2.0")
            .attach(field, Attachment::from_data(xml, format!("{field}.xml")));

        for (index, attachment) in attachments.iter().enumerate() {
            request = request.attach(&format!("attachfile{}", index + 1), attachment.clone());
        }

        for (name, value) in &self.headers.0 {
            request = request.header(name, value);
        }

        if let Some(cookie) = self.session.cookie().await? {
            request = request.header("Cookie", cookie);
        }

        let response = request.await.map_err(Error::Connection)?;

        self.session.remember(&response).await?;

        Ok(response)
    }
}

/// The headers an application adds to the requests. `Debug` shows their names only, because
/// a value may be a secret.
#[derive(Clone, Default)]
struct Headers(Vec<(String, String)>);

impl fmt::Debug for Headers {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_list()
            .entries(self.0.iter().map(|(name, _)| name))
            .finish()
    }
}

/// The certificate authorities of a PEM file.
fn certificate_authorities(
    path: &Path,
) -> Result<Vec<Certificate>, Box<dyn StdError + Send + Sync>> {
    let authorities = Certificate::from_pem_bundle(&fs::read(path)?)?;

    if authorities.is_empty() {
        return Err(
            io::Error::new(io::ErrorKind::InvalidData, "the file holds no certificate").into(),
        );
    }

    Ok(authorities)
}
