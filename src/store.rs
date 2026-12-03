//! The files the client keeps on a storage disk: the PDFs of the documents, and the answers of
//! the Számla Agent.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use laravel::http::client::Response;
use laravel::storage::{self, Contents};
use laravel::time::Dates;

use crate::{ResponseType, SzamlazzhuConfig, xml};

/// What an answer is about, which names its stored file.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Subject {
    Invoice,
    Proforma,
    Receipt,
    Taxpayer,
}

impl Subject {
    fn name(self) -> &'static str {
        match self {
            Self::Invoice => "invoice",
            Self::Proforma => "proforma",
            Self::Receipt => "receipt",
            Self::Taxpayer => "taxpayer",
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Store {
    disk: Option<String>,
    pdf_path: String,
    xml_path: String,
    save_pdf: bool,
    save_response_xml: bool,
}

impl Store {
    pub(crate) fn new(config: &SzamlazzhuConfig) -> Self {
        Self {
            disk: config.storage_disk.clone(),
            pdf_path: config.storage_pdf_path.trim_end_matches('/').to_owned(),
            xml_path: config.storage_xml_path.trim_end_matches('/').to_owned(),
            save_pdf: config.save_pdf,
            save_response_xml: config.save_response_xml,
        }
    }

    /// Stores the PDF of the document with the given number, when the settings ask for it, and
    /// returns its path on the disk.
    ///
    /// A PDF that cannot be stored is logged and left out. It never fails the request: the
    /// document exists at szamlazz.hu by then, and the caller must learn its number.
    pub(crate) async fn pdf(&self, number: Option<&str>, pdf: Option<&[u8]>) -> Option<String> {
        if !self.save_pdf {
            return None;
        }

        let number = number.filter(|number| !number.is_empty())?;
        let path = in_directory(&self.pdf_path, &format!("{number}.pdf"));

        self.put(&path, pdf?).await.then_some(path)
    }

    /// Stores an answer of the Számla Agent, when the settings ask for it.
    ///
    /// An XML answer is stored as it arrived. A text answer has no document of its own, so its
    /// headers and its body are written into one, and so are those of an answer that should be
    /// XML but is not, as a refusal may be.
    pub(crate) async fn answer(
        &self,
        subject: Subject,
        form: ResponseType,
        response: &Response,
        failed: bool,
    ) {
        if !self.save_response_xml {
            return;
        }

        let file = format!(
            "response-{}{}-{}-{}.xml",
            if failed { "error-" } else { "" },
            subject.name(),
            match form {
                ResponseType::Text => "text",
                ResponseType::Xml => "xml",
            },
            laravel::now().format("%Y-%m-%d_%H-%M-%S"),
        );

        let path = in_directory(&self.xml_path, &file);

        let is_xml =
            form == ResponseType::Xml && roxmltree::Document::parse(&response.text()).is_ok();

        if is_xml {
            self.put(&path, response.bytes()).await;
        } else {
            self.put(&path, text_answer(response)).await;
        }
    }

    /// Writes a file to the disk, and tells whether it is there.
    async fn put(&self, path: &str, contents: impl Contents) -> bool {
        let disk = match &self.disk {
            Some(name) => storage::disk(name),
            None => storage::default_disk(),
        };

        let written = match disk {
            Ok(disk) => disk.put(path, contents).await,
            Err(error) => Err(error),
        };

        match written {
            Ok(()) => {
                tracing::debug!(path, "Stored a file of szamlazz.hu");

                true
            }
            Err(error) => {
                tracing::error!(path, %error, "A file of szamlazz.hu could not be stored");

                false
            }
        }
    }
}

/// A text answer as a document: its headers by their names, and its body. A PDF body is
/// base64 text.
///
/// The `Set-Cookie` headers are left out, because they hold the session id.
fn text_answer(response: &Response) -> String {
    let headers = response.headers();

    let is_pdf = headers
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.to_ascii_lowercase().starts_with("application/pdf"));

    let body = if is_pdf {
        STANDARD.encode(response.bytes())
    } else {
        xml::printable(&response.text())
    };

    xml::plain_document("response", |xml| {
        xml.element("headers", |xml| {
            for (name, value) in headers {
                let name = name.as_str();

                if name != "set-cookie" && is_element_name(name) {
                    let value = String::from_utf8_lossy(value.as_bytes());

                    xml.text(name, xml::printable(&value));
                }
            }
        });

        xml.text("body", body);
    })
}

/// The path of a file in a directory of the disk. An empty directory is the disk's root.
fn in_directory(directory: &str, file: &str) -> String {
    if directory.is_empty() {
        file.to_owned()
    } else {
        format!("{directory}/{file}")
    }
}

/// Whether a header name can be the name of an XML element.
fn is_element_name(name: &str) -> bool {
    let mut characters = name.chars();

    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && characters.all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
}
