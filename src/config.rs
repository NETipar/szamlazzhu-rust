use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;

use laravel::config::Section;
use laravel::time::ExactDuration;

/// The package's settings, read from the `SZAMLAZZHU_*` environment variables.
///
/// An application changes single fields in its `with_config` callback, which runs after the
/// provider has read the environment.
#[derive(Clone, Section)]
#[non_exhaustive]
pub struct SzamlazzhuConfig {
    /// The Számla Agent key of the szamlazz.hu account. `Debug` never shows it.
    #[env("SZAMLAZZHU_API_KEY")]
    pub api_key: String,

    /// The address of the Számla Agent endpoint that API calls are sent to.
    #[env("SZAMLAZZHU_API_URL", default = "https://www.szamlazz.hu/szamla/")]
    pub api_url: String,

    /// Whether szamlazz.hu sends the PDF of a document it creates.
    #[env("SZAMLAZZHU_DOWNLOAD_PDF", default = true)]
    pub download_pdf: bool,

    /// The form szamlazz.hu answers in.
    #[env("SZAMLAZZHU_RESPONSE_TYPE", default = ResponseType::Text)]
    pub response_type: ResponseType,

    /// How long to wait for szamlazz.hu to answer.
    #[env("SZAMLAZZHU_TIMEOUT", seconds, default = 30)]
    pub timeout: ExactDuration,

    /// How long to wait for the connection. Zero keeps the HTTP client's own limit.
    #[env("SZAMLAZZHU_CONNECT_TIMEOUT", seconds, default = 0)]
    pub connect_timeout: ExactDuration,

    /// The name of the aggregator the requests come through, usually empty.
    #[env("SZAMLAZZHU_AGGREGATOR")]
    pub aggregator: String,

    /// The storage disk that keeps the stored PDFs and answers. Without a name, it is the
    /// default disk.
    #[env("SZAMLAZZHU_STORAGE_DISK")]
    pub storage_disk: Option<String>,

    /// The directory of the stored PDFs on the storage disk.
    #[section(default = "szamlazzhu/pdf")]
    pub storage_pdf_path: String,

    /// The directory of the stored answers on the storage disk.
    #[section(default = "szamlazzhu/xml")]
    pub storage_xml_path: String,

    /// Whether the client stores the PDF of a document szamlazz.hu sends.
    #[env("SZAMLAZZHU_SAVE_PDF", default = true)]
    pub save_pdf: bool,

    /// Whether the client stores every answer of the Számla Agent as an XML file.
    #[env("SZAMLAZZHU_SAVE_RESPONSE_XML", default = false)]
    pub save_response_xml: bool,

    /// Where the szamlazz.hu session id is kept between requests.
    #[env("SZAMLAZZHU_SESSION_DRIVER", default = SessionDriver::Cache)]
    pub session_driver: SessionDriver,

    /// The cache store that keeps the session id. Without a name, it is the default store.
    #[env("SZAMLAZZHU_SESSION_CACHE_STORE")]
    pub session_cache_store: Option<String>,

    /// The prefix of the session id's cache key.
    #[section(default = "szamlazzhu_session_")]
    pub session_cache_prefix: String,

    /// How long the session id is kept.
    #[section(default = ExactDuration::from(Duration::from_secs(3600)))]
    pub session_ttl: ExactDuration,

    /// A PEM file of the certificate authorities the client trusts when it connects to
    /// szamlazz.hu, in place of the built-in ones.
    #[env("SZAMLAZZHU_CERT_PATH")]
    pub certification_path: Option<PathBuf>,
}

impl fmt::Debug for SzamlazzhuConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SzamlazzhuConfig")
            .field("api_key", &"[REDACTED]")
            .field("api_url", &self.api_url)
            .field("download_pdf", &self.download_pdf)
            .field("response_type", &self.response_type)
            .field("timeout", &self.timeout)
            .field("connect_timeout", &self.connect_timeout)
            .field("aggregator", &self.aggregator)
            .field("storage_disk", &self.storage_disk)
            .field("storage_pdf_path", &self.storage_pdf_path)
            .field("storage_xml_path", &self.storage_xml_path)
            .field("save_pdf", &self.save_pdf)
            .field("save_response_xml", &self.save_response_xml)
            .field("session_driver", &self.session_driver)
            .field("session_cache_store", &self.session_cache_store)
            .field("session_cache_prefix", &self.session_cache_prefix)
            .field("session_ttl", &self.session_ttl)
            .field("certification_path", &self.certification_path)
            .finish()
    }
}

/// The form szamlazz.hu answers a document request in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ResponseType {
    /// The document's details in the response headers and its PDF as the body. Set as `1`.
    Text,
    /// An XML body, which holds the PDF as text. Set as `2`.
    Xml,
}

impl ResponseType {
    /// The `valaszVerzio` code szamlazz.hu receives.
    pub(crate) fn code(self) -> u8 {
        match self {
            Self::Text => 1,
            Self::Xml => 2,
        }
    }
}

impl FromStr for ResponseType {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "1" => Ok(Self::Text),
            "2" => Ok(Self::Xml),
            _ => Err("expected `1` for a text response or `2` for an XML response"),
        }
    }
}

/// Where the szamlazz.hu session id is kept between requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SessionDriver {
    /// In the application's cache. Set as `cache`.
    Cache,
    /// Nowhere: every request starts a new session. Set as `none`, because the environment
    /// reads `null` as no value.
    Null,
}

impl FromStr for SessionDriver {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "cache" => Ok(Self::Cache),
            "none" | "null" => Ok(Self::Null),
            _ => Err("expected `cache` or `none`"),
        }
    }
}
