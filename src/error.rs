use std::error::Error as StdError;
use std::path::PathBuf;
use std::sync::Arc;

use laravel::http::client;

/// What stops a document from being created. The messages mirror the szamlazz.hu SDK's.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// A delivery note or a corrective invoice asks for the simplified invoice image.
    #[error(
        "Egyszerűsített számlaképet szállítólevél és helyesbítő számla esetén nem lehet használni"
    )]
    SimpleItemsNotAllowed,

    /// A value holds a character that XML cannot carry, such as a control character.
    #[error("Az összeállított XML nem érvényes: tiltott karakter a(z) `{element}` elemben")]
    XmlNotValid {
        /// The element whose value holds the character.
        element: String,
    },

    /// A query by external identifier has an empty identifier.
    #[error("A külső számlaazonosító üres")]
    ExternalIdEmpty,

    /// A payment request holds more credit notes than szamlazz.hu takes.
    #[error("Egy kérésben legfeljebb 5 jóváírás rögzíthető")]
    TooManyCreditNotes,

    /// An invoice holds more attachments than szamlazz.hu takes.
    #[error("Egy számlához legfeljebb 5 fájl csatolható")]
    TooManyAttachments,

    /// The file of the `certification_path` setting cannot be read, or it holds no
    /// certificate.
    #[error("A megadott certifikációs fájl nem használható ({}): {source}", .path.display())]
    Certificate {
        /// The path of the file.
        path: PathBuf,
        /// Why the file cannot be used.
        #[source]
        source: Arc<dyn StdError + Send + Sync>,
    },

    /// The request did not reach szamlazz.hu, or no answer arrived in time. A request that
    /// cannot be sent as it is, such as one with an attachment that cannot be read, fails the
    /// same way.
    #[error("Sikertelen kapcsolódás - {0}")]
    Connection(#[source] client::Error),

    /// The session id could not be read from or written to the cache. The client no longer returns
    /// it: it logs a warning, and the request goes on.
    #[deprecated(
        since = "0.4.0",
        note = "the client no longer returns it: a failing cache is a logged warning"
    )]
    #[error("A munkamenet-azonosító tárolása sikertelen: {0}")]
    SessionStore(#[source] Box<dyn StdError + Send + Sync>),

    /// szamlazz.hu is under maintenance.
    #[error("Az oldal jelenleg karbantartás alatt áll. Kérjük, látogass vissza pár perc múlva.")]
    SystemDown,

    /// The response has no body.
    #[error("A Számla Agent válaszában nincs tartalom!")]
    EmptyResponse,

    /// The response does not come from the Számla Agent: it has none of its headers, and its body
    /// is not one of its documents.
    #[error("Érvénytelen válasz!")]
    InvalidResponse,

    /// The XML body of the response cannot be read.
    #[error("A válasz XML feldolgozása sikertelen: {0}")]
    ResponseXml(String),

    /// The taxpayer query failed. Its error codes are words, not numbers.
    #[error("Agent hiba: [{code}], {message}")]
    TaxpayerQuery {
        /// The error code of the query, empty when it sent none.
        code: String,
        /// The error message of the query.
        message: String,
    },

    /// The Számla Agent refused the request.
    #[error("Agent hiba: [{}], {message}", .code.map_or_else(String::new, |code| code.to_string()))]
    Agent {
        /// The Számla Agent's error code, when it sent a numeric one.
        code: Option<i32>,
        /// The Számla Agent's error message.
        message: String,
    },
}
