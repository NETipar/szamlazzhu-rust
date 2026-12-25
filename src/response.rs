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

/// The message of a refusal that gives none.
const REFUSED: &str = "A Számla Agent elutasította a kérést";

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
    stored_pdf: Option<String>,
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

    /// The path of the PDF on the storage disk, when the client stored it there.
    #[must_use]
    pub fn stored_pdf(&self) -> Option<&str> {
        self.stored_pdf.as_deref()
    }

    /// Whether szamlazz.hu created the document but could not email it to the buyer.
    #[must_use]
    pub fn notification_failed(&self) -> bool {
        self.notification_failed
    }

    /// The answer with the path its PDF was stored at.
    pub(crate) fn stored_at(mut self, path: Option<String>) -> Self {
        self.stored_pdf = path;
        self
    }

    /// Reads the answer to an invoice request. The details come from the `szlahu_*` response
    /// headers in both response types; only the place of the PDF differs. A refusal may come
    /// in an XML body alone, whatever the response type.
    pub(crate) fn parse(
        response: &Response,
        response_type: ResponseType,
        download_pdf: bool,
    ) -> Result<Self, Error> {
        check_answered(response)?;

        let (document, pdf) = match response_type {
            ResponseType::Xml => {
                let mut document = XmlAnswer::read_unless_refused(response)?;
                let pdf = document.pdf.take();

                check_from_agent(response, &document)?;

                (document, pdf)
            }
            ResponseType::Text => {
                let is_pdf = is_pdf(response);

                // The body of a text response is the PDF, or a line of text. A query that
                // fails is answered with an XML document all the same.
                let document = if is_pdf {
                    XmlAnswer::default()
                } else {
                    XmlAnswer::read(&response.text()).unwrap_or_default()
                };

                if !has_agent_header(response) && document.refusal.is_none() {
                    return Err(Error::InvalidResponse);
                }

                (document, is_pdf.then(|| response.bytes().to_vec()))
            }
        };

        let invoice_number = header(response, "szlahu_szamlaszam").or(document.invoice_number);

        let notification_failed = check_accepted(
            response,
            invoice_number.as_deref(),
            document.refusal.as_ref(),
        )?;

        Ok(Self {
            invoice_number,
            invoice_id: header(response, "szlahu_id").and_then(|id| id.trim().parse().ok()),
            buyer_account_url: header(response, "szlahu_vevoifiokurl")
                .map(|url| percent_decode(&url, false)),
            net_total: amount(response, "szlahu_nettovegosszeg"),
            gross_total: amount(response, "szlahu_bruttovegosszeg"),
            receivables: amount(response, "szlahu_kintlevoseg"),
            pdf: pdf.filter(|_| download_pdf),
            stored_pdf: None,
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
            .field("stored_pdf", &self.stored_pdf)
            .field("notification_failed", &self.notification_failed)
            .finish()
    }
}

/// The data of an invoice, as szamlazz.hu describes it.
#[derive(Clone)]
pub struct InvoiceData {
    invoice_number: Option<String>,
    xml: String,
    pdf: Option<Vec<u8>>,
    stored_pdf: Option<String>,
}

impl InvoiceData {
    /// The number of the invoice.
    #[must_use]
    pub fn invoice_number(&self) -> Option<&str> {
        self.invoice_number.as_deref()
    }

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

    /// The path of the PDF on the storage disk, when the client stored it there.
    #[must_use]
    pub fn stored_pdf(&self) -> Option<&str> {
        self.stored_pdf.as_deref()
    }

    /// The answer with the path its PDF was stored at.
    pub(crate) fn stored_at(mut self, path: Option<String>) -> Self {
        self.stored_pdf = path;
        self
    }

    /// Reads the answer to an invoice data query, which is always an XML response: the data
    /// of the invoice, or a document that tells why the query failed.
    pub(crate) fn parse(response: &Response, with_pdf: bool) -> Result<Self, Error> {
        check_answered(response)?;

        let document = XmlAnswer::read_unless_refused(response)?;

        check_from_agent(response, &document)?;
        check_accepted(response, None, document.refusal.as_ref())?;

        Ok(Self {
            invoice_number: header(response, "szlahu_szamlaszam").or(document.invoice_number),
            xml: response.text().into_owned(),
            pdf: document.pdf.filter(|_| with_pdf),
            stored_pdf: None,
        })
    }
}

impl fmt::Debug for InvoiceData {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("InvoiceData")
            .field("invoice_number", &self.invoice_number)
            .field("xml_bytes", &self.xml.len())
            .field("pdf_bytes", &self.pdf.as_ref().map(Vec::len))
            .field("stored_pdf", &self.stored_pdf)
            .finish()
    }
}

/// A receipt, as szamlazz.hu describes it in its answer.
#[derive(Clone)]
pub struct ReceiptResponse {
    id: Option<i64>,
    receipt_number: Option<String>,
    kind: Option<String>,
    reversed: bool,
    reversed_receipt_number: Option<String>,
    created: Option<String>,
    payment_method: Option<String>,
    currency: Option<String>,
    test: bool,
    pdf: Option<Vec<u8>>,
    stored_pdf: Option<String>,
    xml: String,
}

impl ReceiptResponse {
    /// The identifier of the receipt at szamlazz.hu.
    #[must_use]
    pub fn id(&self) -> Option<i64> {
        self.id
    }

    /// The number of the receipt.
    #[must_use]
    pub fn receipt_number(&self) -> Option<&str> {
        self.receipt_number.as_deref()
    }

    /// The type code of the receipt, such as `NY` for a receipt and `SN` for a reverse receipt.
    #[must_use]
    pub fn kind(&self) -> Option<&str> {
        self.kind.as_deref()
    }

    /// Whether the receipt has been reversed.
    #[must_use]
    pub fn is_reversed(&self) -> bool {
        self.reversed
    }

    /// The number of the receipt that a reverse receipt reverses.
    #[must_use]
    pub fn reversed_receipt_number(&self) -> Option<&str> {
        self.reversed_receipt_number.as_deref()
    }

    /// The date of issue, as szamlazz.hu writes it.
    #[must_use]
    pub fn created(&self) -> Option<&str> {
        self.created.as_deref()
    }

    /// The payment method, as szamlazz.hu writes it.
    #[must_use]
    pub fn payment_method(&self) -> Option<&str> {
        self.payment_method.as_deref()
    }

    /// The currency, as szamlazz.hu writes it.
    #[must_use]
    pub fn currency(&self) -> Option<&str> {
        self.currency.as_deref()
    }

    /// Whether the receipt was created by a test account.
    #[must_use]
    pub fn is_test(&self) -> bool {
        self.test
    }

    /// The PDF of the receipt, when the `download_pdf` setting asks for it.
    #[must_use]
    pub fn pdf(&self) -> Option<&[u8]> {
        self.pdf.as_deref()
    }

    /// The path of the PDF on the storage disk, when the client stored it there.
    #[must_use]
    pub fn stored_pdf(&self) -> Option<&str> {
        self.stored_pdf.as_deref()
    }

    /// The answer with the path its PDF was stored at.
    pub(crate) fn stored_at(mut self, path: Option<String>) -> Self {
        self.stored_pdf = path;
        self
    }

    /// The XML document of the answer, which also holds the receipt's items, totals and
    /// payments.
    #[must_use]
    pub fn xml(&self) -> &str {
        &self.xml
    }

    /// Reads the answer to a receipt request. It is an XML document in both response types,
    /// and it reports success and errors itself, not in the headers.
    pub(crate) fn parse(response: &Response, download_pdf: bool) -> Result<Self, Error> {
        check_answered(response)?;

        let xml = response.text().into_owned();
        let document = parse_xml(&xml)?;
        let root = document.root_element();

        if child_text(root, "sikeres") != Some("true") {
            return Err(Error::Agent {
                code: child_text(root, "hibakod").and_then(|code| code.trim().parse().ok()),
                message: child_text(root, "hibauzenet")
                    .unwrap_or_default()
                    .to_owned(),
            });
        }

        let pdf = child_text(root, "nyugtaPdf")
            .filter(|_| download_pdf)
            .map(decode_base64)
            .transpose()?;

        let base = child(root, "nyugta").and_then(|receipt| child(receipt, "alap"));
        let text = |name| {
            base.and_then(|base| child_text(base, name))
                .map(str::to_owned)
        };

        Ok(Self {
            id: text("id").and_then(|id| id.trim().parse().ok()),
            receipt_number: text("nyugtaszam"),
            kind: text("tipus"),
            reversed: text("stornozott").as_deref() == Some("true"),
            reversed_receipt_number: text("stornozottNyugtaszam"),
            created: text("kelt"),
            payment_method: text("fizmod"),
            currency: text("penznem"),
            test: text("teszt").as_deref() == Some("true"),
            pdf,
            stored_pdf: None,
            xml,
        })
    }
}

impl fmt::Debug for ReceiptResponse {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ReceiptResponse")
            .field("id", &self.id)
            .field("receipt_number", &self.receipt_number)
            .field("kind", &self.kind)
            .field("reversed", &self.reversed)
            .field("reversed_receipt_number", &self.reversed_receipt_number)
            .field("created", &self.created)
            .field("payment_method", &self.payment_method)
            .field("currency", &self.currency)
            .field("test", &self.test)
            .field("pdf_bytes", &self.pdf.as_ref().map(Vec::len))
            .field("stored_pdf", &self.stored_pdf)
            .field("xml_bytes", &self.xml.len())
            .finish()
    }
}

/// What the tax authority's registry holds about a taxpayer.
#[derive(Debug, Clone)]
pub struct TaxpayerResponse {
    request_id: Option<String>,
    timestamp: Option<String>,
    request_version: Option<String>,
    valid: bool,
    has_data: bool,
    xml: String,
}

impl TaxpayerResponse {
    /// The identifier of the query at the tax authority.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    /// When the tax authority answered, as it writes it.
    #[must_use]
    pub fn timestamp(&self) -> Option<&str> {
        self.timestamp.as_deref()
    }

    /// The version of the tax authority's interface.
    #[must_use]
    pub fn request_version(&self) -> Option<&str> {
        self.request_version.as_deref()
    }

    /// Whether the tax number belongs to a valid taxpayer.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.valid
    }

    /// Whether the answer holds the taxpayer's data, such as its name and address.
    #[must_use]
    pub fn has_data(&self) -> bool {
        self.has_data
    }

    /// The XML document of the answer, which holds the taxpayer's data.
    #[must_use]
    pub fn xml(&self) -> &str {
        &self.xml
    }

    /// Reads the answer to a taxpayer query: the tax authority's XML document, whose elements
    /// are read by their local names, whatever namespace prefixes it uses.
    pub(crate) fn parse(response: &Response) -> Result<Self, Error> {
        check_answered(response)?;

        let xml = response.text().into_owned();
        let document = parse_xml(&xml)?;
        let root = document.root_element();
        let result = child(root, "result");
        let result_text = |name| result.and_then(|result| child_text(result, name));

        if result_text("funcCode") != Some("OK") {
            return Err(Error::TaxpayerQuery {
                code: result_text("errorCode").unwrap_or_default().to_owned(),
                message: result_text("message").unwrap_or_default().to_owned(),
            });
        }

        let header = child(root, "header");
        let header_text = |name| {
            header
                .and_then(|header| child_text(header, name))
                .map(str::to_owned)
        };

        Ok(Self {
            request_id: header_text("requestId"),
            timestamp: header_text("timestamp"),
            request_version: header_text("requestVersion"),
            valid: child_text(root, "taxpayerValidity") == Some("true"),
            has_data: child(root, "taxpayerData")
                .is_some_and(|data| data.children().any(|node| node.is_element())),
            xml,
        })
    }
}

/// Reads the answer to a request that only succeeds or fails, such as a deletion.
pub(crate) fn check_done(response: &Response) -> Result<(), Error> {
    check_answered(response)?;

    let document = XmlAnswer::read(&response.text()).unwrap_or_default();

    check_from_agent(response, &document)?;
    check_accepted(response, None, document.refusal.as_ref())?;

    Ok(())
}

/// What the XML body of an answer to an invoice request tells besides the headers.
#[derive(Debug, Default)]
struct XmlAnswer {
    /// Whether the document is one the Számla Agent sends, and not, say, the XHTML error page of
    /// a server in between.
    from_agent: bool,
    /// The error of an `xmlszamlavalasz` document that says the request did not succeed.
    refusal: Option<Refusal>,
    /// The number of the invoice: of the one an `xmlszamlavalasz` document reports, or of the
    /// one a `szamla` document describes.
    invoice_number: Option<String>,
    /// The PDF the document holds in its `pdf` element, as base64 text.
    pdf: Option<Vec<u8>>,
}

/// The error code and message a refused request is answered with.
#[derive(Debug)]
struct Refusal {
    code: Option<i32>,
    message: String,
}

impl XmlAnswer {
    fn read(body: &str) -> Result<Self, Error> {
        let document = parse_xml(body)?;
        let root = document.root_element();
        let text = |name| child_text(root, name).map(str::trim);

        let from_agent = child(root, "sikeres").is_some() || root.tag_name().name() == "szamla";

        let refusal = (text("sikeres") == Some("false")).then(|| Refusal {
            code: text("hibakod").and_then(|code| code.parse().ok()),
            message: text("hibauzenet").unwrap_or_default().to_owned(),
        });

        let invoice_number = text("szamlaszam")
            .or_else(|| {
                child(root, "alap")
                    .and_then(|base| child_text(base, "szamlaszam"))
                    .map(str::trim)
            })
            .filter(|number| !number.is_empty())
            .map(str::to_owned);

        let pdf = document
            .descendants()
            .find(|node| node.tag_name().name() == "pdf")
            .and_then(|node| node.text())
            .map(decode_base64)
            .transpose()?;

        Ok(Self {
            from_agent,
            refusal,
            invoice_number,
            pdf,
        })
    }

    /// Reads the body of an answer that is an XML document. When the headers already tell an
    /// error, the body need not be one: the refusal is the headers' to tell.
    fn read_unless_refused(response: &Response) -> Result<Self, Error> {
        match Self::read(&response.text()) {
            Err(_) if error_in_headers(response).is_some() => Ok(Self::default()),
            document => document,
        }
    }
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

/// Checks that the answer is the Számla Agent's, by its headers or by its document: the page of
/// another server is never a success.
fn check_from_agent(response: &Response, document: &XmlAnswer) -> Result<(), Error> {
    if has_agent_header(response) || document.from_agent {
        Ok(())
    } else {
        Err(Error::InvalidResponse)
    }
}

fn has_agent_header(response: &Response) -> bool {
    response
        .headers()
        .keys()
        .any(|name| name.as_str().starts_with("szlahu_"))
}

/// Checks that the Számla Agent reported no error: in the headers, where most requests carry
/// it, or in the XML body, where a query carries it alone. An invoice that it created but
/// could not email to the buyer is not a failure: the result tells whether that happened.
fn check_accepted(
    response: &Response,
    invoice_number: Option<&str>,
    in_body: Option<&Refusal>,
) -> Result<bool, Error> {
    let in_body = in_body.map(|refusal| (refusal.code, refusal.message.clone()));

    let Some((code, message)) = error_in_headers(response).or(in_body) else {
        return Ok(false);
    };

    let has_number = invoice_number.is_some_and(|number| !number.is_empty());

    if has_number && code == Some(NOTIFICATION_SEND_FAILED) {
        return Ok(true);
    }

    Err(Error::Agent {
        code,
        message: if message.is_empty() && code.is_none() {
            REFUSED.to_owned()
        } else {
            message
        },
    })
}

/// The error code and message of the `szlahu_error*` headers, when the answer has them.
fn error_in_headers(response: &Response) -> Option<(Option<i32>, String)> {
    let code = header(response, "szlahu_error_code").unwrap_or_default();
    let message =
        header(response, "szlahu_error").map_or_default(|message| percent_decode(&message, true));

    (!code.is_empty() || !message.is_empty()).then(|| (code.trim().parse().ok(), message))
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

fn parse_xml(body: &str) -> Result<roxmltree::Document<'_>, Error> {
    roxmltree::Document::parse(body).map_err(|error| Error::ResponseXml(error.to_string()))
}

/// The child element with the given local name, whatever its namespace.
fn child<'a, 'input>(
    parent: roxmltree::Node<'a, 'input>,
    name: &str,
) -> Option<roxmltree::Node<'a, 'input>> {
    parent
        .children()
        .find(|node| node.is_element() && node.tag_name().name() == name)
}

/// The text of the child element with the given local name.
fn child_text<'a>(parent: roxmltree::Node<'a, '_>, name: &str) -> Option<&'a str> {
    child(parent, name).and_then(|node| node.text())
}

/// Decodes base64 text, which szamlazz.hu may break into lines.
fn decode_base64(encoded: &str) -> Result<Vec<u8>, Error> {
    let encoded: String = encoded.split_whitespace().collect();

    STANDARD
        .decode(encoded)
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
