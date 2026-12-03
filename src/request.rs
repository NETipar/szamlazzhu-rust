//! The request documents the client sends to the Számla Agent.

use crate::Invoice;
use crate::error::Error;
use crate::xml;

/// The client settings that go into the `beallitasok` element of an invoice request.
#[derive(Debug, Clone, Copy)]
pub(crate) struct InvoiceSettings<'a> {
    /// The Számla Agent key of the szamlazz.hu account.
    pub(crate) api_key: &'a str,
    /// Whether the response carries the PDF of the document.
    pub(crate) download_pdf: bool,
    /// The `valaszVerzio` code: 1 for a text response, 2 for an XML response.
    pub(crate) response_version: u8,
    /// The name of the aggregator the request comes through, usually empty.
    pub(crate) aggregator: &'a str,
}

/// Builds the `xmlszamla` document, which creates an invoice of any kind.
pub(crate) fn invoice_xml(
    settings: &InvoiceSettings<'_>,
    invoice: &Invoice,
) -> Result<String, Error> {
    invoice.validate()?;

    xml::document("xmlszamla", "agent", |xml| {
        xml.element("beallitasok", |xml| {
            xml.text("szamlaagentkulcs", settings.api_key);
            xml.text("eszamla", true);
            xml.text("szamlaLetoltes", settings.download_pdf);
            xml.text("szamlaLetoltesPld", 1);
            // The agent XSD requires `valaszVerzio` before `aggregator` when it creates an invoice.
            xml.text("valaszVerzio", settings.response_version);
            xml.text("aggregator", settings.aggregator);
        });

        invoice.write_xml(xml);
    })
}

#[cfg(test)]
mod tests;
