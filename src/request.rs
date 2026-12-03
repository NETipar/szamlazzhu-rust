//! The request documents the client sends to the Számla Agent.

use crate::error::Error;
use crate::xml::{self, XmlWriter};
use crate::{Invoice, InvoiceLookup, InvoicePayment, ProformaLookup, ReverseInvoice};

/// A request document, and the form field the Számla Agent reads it from.
#[derive(Debug)]
pub(crate) struct Request {
    pub(crate) field: &'static str,
    pub(crate) xml: String,
}

/// The client settings that go into the requests.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Settings<'a> {
    /// The Számla Agent key of the szamlazz.hu account.
    pub(crate) api_key: &'a str,
    /// Whether the response carries the PDF of the document.
    pub(crate) download_pdf: bool,
    /// The `valaszVerzio` code: 1 for a text response, 2 for an XML response.
    pub(crate) response_version: u8,
    /// The name of the aggregator the request comes through, usually empty.
    pub(crate) aggregator: &'a str,
}

/// The `xmlszamla` document, which creates an invoice of any kind.
pub(crate) fn invoice(settings: &Settings<'_>, invoice: &Invoice) -> Result<Request, Error> {
    invoice.validate()?;

    let xml = xml::document("xmlszamla", "agent", |xml| {
        xml.element("beallitasok", |xml| {
            document_settings(xml, settings);
            // The agent XSD requires `valaszVerzio` before `aggregator` when it creates an invoice.
            xml.text("valaszVerzio", settings.response_version);
            xml.text("aggregator", settings.aggregator);
        });

        invoice.write_xml(xml);
    })?;

    Ok(Request {
        field: "action-xmlagentxmlfile",
        xml,
    })
}

/// The `xmlszamlast` document, which creates the reverse invoice of an invoice.
pub(crate) fn reverse_invoice(
    settings: &Settings<'_>,
    invoice: &ReverseInvoice,
) -> Result<Request, Error> {
    let xml = xml::document("xmlszamlast", "agentst", |xml| {
        xml.element("beallitasok", |xml| {
            document_settings(xml, settings);
            // The agentst XSD requires `aggregator` before `valaszVerzio`, the other way around.
            xml.text("aggregator", settings.aggregator);
            xml.text("valaszVerzio", settings.response_version);
        });

        invoice.write_xml(xml);
    })?;

    Ok(Request {
        field: "action-szamla_agent_st",
        xml,
    })
}

/// The `xmlszamlakifiz` document, which records payments on an invoice. Its answer is always a
/// text response.
pub(crate) fn payment(settings: &Settings<'_>, payment: &InvoicePayment) -> Result<Request, Error> {
    payment.validate()?;

    let xml = xml::document("xmlszamlakifiz", "agentkifiz", |xml| {
        xml.element("beallitasok", |xml| {
            xml.text("szamlaagentkulcs", settings.api_key);
            xml.text("szamlaszam", payment.invoice_number());
            xml.text("additiv", payment.is_additive());
            xml.text("aggregator", settings.aggregator);
            xml.text("valaszVerzio", 1);
        });

        payment.write_xml(xml);
    })?;

    Ok(Request {
        field: "action-szamla_agent_kifiz",
        xml,
    })
}

/// The `xmlszamladbkdel` document, which deletes a proforma invoice.
pub(crate) fn proforma_deletion(
    settings: &Settings<'_>,
    proforma: &ProformaLookup,
) -> Result<Request, Error> {
    let xml = xml::document("xmlszamladbkdel", "dijbekerodel", |xml| {
        xml.element("beallitasok", |xml| {
            xml.text("szamlaagentkulcs", settings.api_key);
        });

        xml.element("fejlec", |xml| match proforma {
            ProformaLookup::Number(number) => xml.text("szamlaszam", number),
            ProformaLookup::OrderNumber(order_number) => xml.text("rendelesszam", order_number),
        });
    })?;

    Ok(Request {
        field: "action-szamla_agent_dijbekero_torlese",
        xml,
    })
}

/// The `xmlszamlaxml` document, which asks for the data of an invoice, with its PDF when `pdf`
/// is set.
pub(crate) fn invoice_data(
    settings: &Settings<'_>,
    invoice: &InvoiceLookup,
    pdf: bool,
) -> Result<Request, Error> {
    let (number, order_number, external_id) = invoice.parts()?;

    let xml = xml::document("xmlszamlaxml", "agentxml", |xml| {
        xml.text("szamlaagentkulcs", settings.api_key);
        xml.text("szamlaszam", number);
        xml.text("rendelesSzam", order_number);
        xml.text("pdf", pdf);
        xml.optional("szamlaKulsoAzon", external_id);
    })?;

    Ok(Request {
        field: "action-szamla_agent_xml",
        xml,
    })
}

/// The `xmlszamlapdf` document, which asks for the PDF of an invoice.
pub(crate) fn invoice_pdf(
    settings: &Settings<'_>,
    invoice: &InvoiceLookup,
) -> Result<Request, Error> {
    let (number, order_number, external_id) = invoice.parts()?;

    let xml = xml::document("xmlszamlapdf", "agentpdf", |xml| {
        xml.text("szamlaagentkulcs", settings.api_key);
        xml.text("szamlaszam", number);
        xml.text("rendelesSzam", order_number);
        xml.text("valaszVerzio", settings.response_version);
        xml.optional("szamlaKulsoAzon", external_id);
    })?;

    Ok(Request {
        field: "action-szamla_agent_pdf",
        xml,
    })
}

/// The settings a request that creates a document starts with.
fn document_settings(xml: &mut XmlWriter, settings: &Settings<'_>) {
    xml.text("szamlaagentkulcs", settings.api_key);
    xml.text("eszamla", true);
    xml.text("szamlaLetoltes", settings.download_pdf);
    xml.text("szamlaLetoltesPld", 1);
}
