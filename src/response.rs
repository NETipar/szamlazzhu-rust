//! The answers of the Számla Agent.

use std::fmt;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use laravel::http::client::Response;
use laravel::numeric::Decimal;

use crate::ResponseType;
use crate::error::Error;

/// The Számla Agent's error code for an invoice it created but could not email to the buyer.
const NOTIFICATION_SEND_FAILED: i32 = 56;

/// A document szamlazz.hu created: its number, its totals and its PDF.
#[derive(Clone)]
pub struct InvoiceResponse {
    invoice_number: Option<String>,
    invoice_id: Option<i64>,
    buyer_account_url: Option<String>,
    net_total: Option<Decimal>,
    gross_total: Option<Decimal>,
    receivables: Option<Decimal>,
    pdf: Option<Vec<u8>>,
    notification_failed: bool,
}

impl InvoiceResponse {
    /// The number of the document.
    #[must_use]
    pub fn invoice_number(&self) -> Option<&str> {
        self.invoice_number.as_deref()
    }

    /// The identifier of the document at szamlazz.hu.
    #[must_use]
    pub fn invoice_id(&self) -> Option<i64> {
        self.invoice_id
    }

    /// The address where the buyer reaches the document in their szamlazz.hu account.
    #[must_use]
    pub fn buyer_account_url(&self) -> Option<&str> {
        self.buyer_account_url.as_deref()
    }

    /// The net total of the document.
    #[must_use]
    pub fn net_total(&self) -> Option<&Decimal> {
        self.net_total.as_ref()
    }

    /// The gross total of the document.
    #[must_use]
    pub fn gross_total(&self) -> Option<&Decimal> {
        self.gross_total.as_ref()
    }

    /// The amount the buyer still owes.
    #[must_use]
    pub fn receivables(&self) -> Option<&Decimal> {
        self.receivables.as_ref()
    }

    /// The PDF of the document, when the `download_pdf` setting asks for it.
    #[must_use]
    pub fn pdf(&self) -> Option<&[u8]> {
        self.pdf.as_deref()
    }

    /// Whether szamlazz.hu created the document but could not email it to the buyer.
    #[must_use]
    pub fn notification_failed(&self) -> bool {
        self.notification_failed
    }

    /// Reads the answer to an invoice request. The details come from the `szlahu_*` response
    /// headers in both response types; only the place of the PDF differs.
    pub(crate) fn parse(
        response: &Response,
        response_type: ResponseType,
        download_pdf: bool,
    ) -> Result<Self, Error> {
        check_answered(response)?;

        let pdf = match response_type {
            ResponseType::Xml => pdf_in_xml(&response.text())?,
            ResponseType::Text => {
                let from_agent = response
                    .headers()
                    .keys()
                    .any(|name| name.as_str().contains("szlahu_"));

                if !from_agent {
                    return Err(Error::InvalidResponse);
                }

                is_pdf(response).then(|| response.bytes().to_vec())
            }
        };

        let invoice_number = header(response, "szlahu_szamlaszam");
        let notification_failed = check_accepted(response, invoice_number.as_deref())?;

        Ok(Self {
            invoice_number,
            invoice_id: header(response, "szlahu_id").and_then(|id| id.trim().parse().ok()),
            buyer_account_url: header(response, "szlahu_vevoifiokurl")
                .map(|url| percent_decode(&url, false)),
            net_total: amount(response, "szlahu_nettovegosszeg"),
            gross_total: amount(response, "szlahu_bruttovegosszeg"),
            receivables: amount(response, "szlahu_kintlevoseg"),
            pdf: pdf.filter(|_| download_pdf),
            notification_failed,
        })
    }
}

impl fmt::Debug for InvoiceResponse {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("InvoiceResponse")
            .field("invoice_number", &self.invoice_number)
            .field("invoice_id", &self.invoice_id)
            .field("buyer_account_url", &self.buyer_account_url)
            .field("net_total", &self.net_total)
            .field("gross_total", &self.gross_total)
            .field("receivables", &self.receivables)
            .field("pdf_bytes", &self.pdf.as_ref().map(Vec::len))
            .field("notification_failed", &self.notification_failed)
            .finish()
    }
}

/// The data of an invoice, as szamlazz.hu describes it.
#[derive(Clone)]
pub struct InvoiceData {
    xml: String,
    pdf: Option<Vec<u8>>,
}

impl InvoiceData {
    /// The XML document that holds the invoice's data.
    #[must_use]
    pub fn xml(&self) -> &str {
        &self.xml
    }

    /// The PDF of the invoice, when the query asked for it.
    #[must_use]
    pub fn pdf(&self) -> Option<&[u8]> {
        self.pdf.as_deref()
    }

    /// Reads the answer to an invoice data query, which is always an XML response.
    pub(crate) fn parse(response: &Response, with_pdf: bool) -> Result<Self, Error> {
        check_answered(response)?;

        let xml = response.text().into_owned();
        let pdf = pdf_in_xml(&xml)?;

        check_accepted(response, None)?;

        Ok(Self {
            xml,
            pdf: pdf.filter(|_| with_pdf),
        })
    }
}

impl fmt::Debug for InvoiceData {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("InvoiceData")
            .field("xml_bytes", &self.xml.len())
            .field("pdf_bytes", &self.pdf.as_ref().map(Vec::len))
            .finish()
    }
}

/// Reads the answer to a request that only succeeds or fails, such as a deletion.
pub(crate) fn check_done(response: &Response) -> Result<(), Error> {
    check_answered(response)?;
    check_accepted(response, None)?;

    Ok(())
}

/// Checks that szamlazz.hu is up and that it sent a body.
fn check_answered(response: &Response) -> Result<(), Error> {
    if header(response, "szlahu_down").is_some_and(|down| !down.is_empty()) {
        return Err(Error::SystemDown);
    }

    if response.bytes().is_empty() {
        return Err(Error::EmptyResponse);
    }

    Ok(())
}

/// Checks that the Számla Agent reported no error in the headers. An invoice that it created
/// but could not email to the buyer is not a failure: the result tells whether that happened.
fn check_accepted(response: &Response, invoice_number: Option<&str>) -> Result<bool, Error> {
    let error_code = header(response, "szlahu_error_code").unwrap_or_default();
    let error_message =
        header(response, "szlahu_error").map_or_default(|message| percent_decode(&message, true));

    let failed = !error_code.is_empty() || !error_message.is_empty();
    let code = error_code.trim().parse::<i32>().ok();
    let has_number = invoice_number.is_some_and(|number| !number.is_empty());
    let notification_failed = has_number && code == Some(NOTIFICATION_SEND_FAILED);

    if failed && !notification_failed {
        return Err(Error::Agent {
            code,
            message: error_message,
        });
    }

    Ok(notification_failed)
}

/// A header's value as text, whatever bytes it holds.
fn header(response: &Response, name: &str) -> Option<String> {
    response
        .headers()
        .get(name)
        .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned())
}

fn amount(response: &Response, name: &str) -> Option<Decimal> {
    header(response, name).and_then(|amount| amount.trim().parse().ok())
}

/// Whether the body of a text response is the PDF of the document.
fn is_pdf(response: &Response) -> bool {
    let content_type = header(response, "content-type").unwrap_or_default();
    let disposition = header(response, "content-disposition").unwrap_or_default();

    content_type
        .to_ascii_lowercase()
        .starts_with("application/pdf")
        || disposition.to_ascii_lowercase().contains("pdf")
}

/// The PDF an XML response holds in its `pdf` element, as base64 text.
fn pdf_in_xml(body: &str) -> Result<Option<Vec<u8>>, Error> {
    let document =
        roxmltree::Document::parse(body).map_err(|error| Error::ResponseXml(error.to_string()))?;

    let Some(encoded) = document
        .descendants()
        .find(|node| node.tag_name().name() == "pdf")
        .and_then(|node| node.text())
    else {
        return Ok(None);
    };

    let encoded: String = encoded.split_whitespace().collect();

    STANDARD
        .decode(encoded)
        .map(Some)
        .map_err(|error| Error::ResponseXml(error.to_string()))
}

/// Decodes the percent-encoding szamlazz.hu applies to header values. With `plus_as_space`, a
/// `+` is a space, as in a query string.
fn percent_decode(value: &str, plus_as_space: bool) -> String {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while let Some(&byte) = bytes.get(index) {
        let escaped = bytes
            .get(index + 1..index + 3)
            .filter(|digits| digits.iter().all(u8::is_ascii_hexdigit))
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());

        match (byte, escaped) {
            (b'%', Some(escaped)) => {
                decoded.push(escaped);
                index += 3;
            }
            (b'+', _) if plus_as_space => {
                decoded.push(b' ');
                index += 1;
            }
            _ => {
                decoded.push(byte);
                index += 1;
            }
        }
    }

    String::from_utf8_lossy(&decoded).into_owned()
}
