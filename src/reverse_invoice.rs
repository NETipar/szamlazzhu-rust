use laravel::time::civil::Date;

use crate::InvoiceTemplate;
use crate::xml::XmlWriter;

/// The reverse (storno) invoice of an invoice.
#[derive(Debug, Clone)]
pub struct ReverseInvoice {
    invoice_number: String,
    issue_date: Option<Date>,
    fulfillment_date: Option<Date>,
    comment: Option<String>,
    template: Option<InvoiceTemplate>,
}

impl ReverseInvoice {
    /// The reverse invoice of the invoice with the given number.
    #[must_use]
    pub fn new(invoice_number: impl Into<String>) -> Self {
        Self {
            invoice_number: invoice_number.into(),
            issue_date: None,
            fulfillment_date: None,
            comment: None,
            template: None,
        }
    }

    /// The date of issue.
    #[must_use]
    pub fn issue_date(mut self, issue_date: Date) -> Self {
        self.issue_date = Some(issue_date);
        self
    }

    /// The date of fulfillment.
    #[must_use]
    pub fn fulfillment_date(mut self, fulfillment_date: Date) -> Self {
        self.fulfillment_date = Some(fulfillment_date);
        self
    }

    /// A comment printed on the document.
    #[must_use]
    pub fn comment(mut self, comment: impl Into<String>) -> Self {
        self.comment = Some(comment.into());
        self
    }

    /// The layout of the invoice image.
    #[must_use]
    pub fn template(mut self, template: InvoiceTemplate) -> Self {
        self.template = Some(template);
        self
    }

    /// Writes the `fejlec` element, in the order the reverse invoice XSD fixes.
    pub(crate) fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("fejlec", |xml| {
            xml.text("szamlaszam", &self.invoice_number);
            xml.optional("keltDatum", self.issue_date);
            xml.optional("teljesitesDatum", self.fulfillment_date);
            xml.optional("megjegyzes", self.comment.as_deref());
            xml.text("tipus", "SS");
            xml.optional("szamlaSablon", self.template);
        });
    }
}
