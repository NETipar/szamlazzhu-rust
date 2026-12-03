use laravel::http::client::{Attachment, Client, Response};

use crate::error::Error;
use crate::request::{self, InvoiceSettings};
use crate::response::InvoiceResponse;
use crate::session::Session;
use crate::{Invoice, SzamlazzhuConfig};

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
        let settings = InvoiceSettings {
            api_key: &self.config.api_key,
            download_pdf: self.config.download_pdf,
            response_version: self.config.response_type.code(),
            aggregator: &self.config.aggregator,
        };

        let xml = request::invoice_xml(&settings, invoice)?;
        let response = self.send("action-xmlagentxmlfile", xml).await?;

        InvoiceResponse::parse(
            &response,
            self.config.response_type,
            self.config.download_pdf,
        )
    }

    /// Posts a request document as the file of the form field the Számla Agent reads it from,
    /// within the kept session.
    async fn send(&self, field: &str, xml: String) -> Result<Response, Error> {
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
