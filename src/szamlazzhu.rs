use laravel::http::client::{Attachment, Client, Response};

use crate::error::Error;
use crate::request::{self, Request, Settings};
use crate::response::{self, InvoiceData, InvoiceResponse};
use crate::session::Session;
use crate::{
    Invoice, InvoiceLookup, InvoicePayment, ProformaLookup, ResponseType, ReverseInvoice,
    SzamlazzhuConfig,
};

/// The szamlazz.hu client, which handlers receive as `Inject<Szamlazzhu>`.
#[derive(Debug, Clone)]
pub struct Szamlazzhu {
    config: SzamlazzhuConfig,
    http: Client,
    session: Session,
}

impl Szamlazzhu {
    /// Builds a client from the package's settings.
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

        Self {
            config: config.clone(),
            http,
            session: Session::new(config),
        }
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
        let response = self.send(request).await?;

        InvoiceResponse::parse(
            &response,
            self.config.response_type,
            self.config.download_pdf,
        )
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
        let response = self.send(request).await?;

        InvoiceResponse::parse(
            &response,
            self.config.response_type,
            self.config.download_pdf,
        )
    }

    /// Records payments on an invoice.
    ///
    /// # Errors
    ///
    /// Fails when the request holds more credit notes than szamlazz.hu takes, when szamlazz.hu
    /// cannot be reached, and when the Számla Agent refuses the request.
    pub async fn pay_invoice(&self, payment: &InvoicePayment) -> Result<InvoiceResponse, Error> {
        let request = request::payment(&self.settings(), payment)?;
        let response = self.send(request).await?;

        // The Számla Agent answers a payment with a text response, whatever the settings ask.
        InvoiceResponse::parse(&response, ResponseType::Text, self.config.download_pdf)
    }

    /// Deletes a proforma invoice.
    ///
    /// # Errors
    ///
    /// Fails when szamlazz.hu cannot be reached, and when the Számla Agent refuses the request.
    pub async fn delete_proforma(&self, proforma: &ProformaLookup) -> Result<(), Error> {
        let request = request::proforma_deletion(&self.settings(), proforma)?;
        let response = self.send(request).await?;

        response::check_done(&response)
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
        let response = self.send(request).await?;

        InvoiceData::parse(&response, with_pdf)
    }

    /// Asks for the PDF of an invoice.
    ///
    /// # Errors
    ///
    /// Fails as [`invoice_data`](Self::invoice_data) does.
    pub async fn invoice_pdf(&self, invoice: &InvoiceLookup) -> Result<InvoiceResponse, Error> {
        let request = request::invoice_pdf(&self.settings(), invoice)?;
        let response = self.send(request).await?;

        InvoiceResponse::parse(&response, self.config.response_type, true)
    }

    fn settings(&self) -> Settings<'_> {
        Settings {
            api_key: &self.config.api_key,
            download_pdf: self.config.download_pdf,
            response_version: self.config.response_type.code(),
            aggregator: &self.config.aggregator,
        }
    }

    /// Posts a request document as the file of the form field the Számla Agent reads it from,
    /// within the kept session.
    async fn send(&self, request: Request) -> Result<Response, Error> {
        let Request { field, xml } = request;

        let mut request = self
            .http
            .post(&self.config.api_url)
            .header("charset", "UTF-8")
            .header("API", "2.0")
            .attach(field, Attachment::from_data(xml, format!("{field}.xml")));

        if let Some(cookie) = self.session.cookie().await? {
            request = request.header("Cookie", cookie);
        }

        let response = request.await.map_err(Error::Connection)?;

        self.session.remember(&response).await?;

        Ok(response)
    }
}
