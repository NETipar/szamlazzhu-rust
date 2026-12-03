use laravel::http::client::Attachment;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::error::Error;
use crate::xml::XmlWriter;
use crate::{
    Buyer, Currency, InvoiceItem, InvoiceTemplate, Language, PaymentMethod, Seller, Waybill,
};

/// What kind of document an [`Invoice`] is. szamlazz.hu creates all of them from the same
/// request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum InvoiceKind {
    /// An invoice.
    #[default]
    Invoice,
    /// A prepayment invoice.
    Prepayment,
    /// A final invoice, which closes a prepayment invoice.
    Final,
    /// A corrective invoice, which modifies an earlier invoice.
    Corrective,
    /// A proforma invoice.
    Proforma,
    /// A delivery note.
    DeliveryNote,
}

/// An invoice, or one of the documents szamlazz.hu creates like an invoice: a prepayment, final
/// or corrective invoice, a proforma invoice, or a delivery note.
#[derive(Debug, Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the flags are the header's independent switches"
)]
pub struct Invoice {
    kind: InvoiceKind,
    issue_date: Option<Date>,
    fulfillment_date: Option<Date>,
    payment_due: Option<Date>,
    payment_method: Option<PaymentMethod>,
    currency: Option<Currency>,
    language: Option<Language>,
    comment: Option<String>,
    exchange_bank: Option<String>,
    exchange_rate: Option<Decimal>,
    order_number: Option<String>,
    proforma_number: Option<String>,
    prepayment_invoice_number: Option<String>,
    corrected_invoice_number: Option<String>,
    extra_logo: Option<String>,
    prefix: Option<String>,
    correction_to_pay: Option<Decimal>,
    paid: bool,
    eu_vat: bool,
    template: Option<InvoiceTemplate>,
    preview_pdf: bool,
    simple_items: bool,
    seller: Option<Seller>,
    buyer: Option<Buyer>,
    waybill: Option<Waybill>,
    items: Vec<InvoiceItem>,
    attachments: Vec<Attachment>,
}

impl Invoice {
    /// The most files szamlazz.hu takes with one invoice.
    pub const ATTACHMENTS_LIMIT: usize = 5;

    /// An invoice.
    #[must_use]
    pub fn new() -> Self {
        Self::of_kind(InvoiceKind::Invoice)
    }

    /// A prepayment invoice.
    #[must_use]
    pub fn prepayment() -> Self {
        Self::of_kind(InvoiceKind::Prepayment)
    }

    /// A final invoice. Name the prepayment invoice it closes with
    /// [`prepayment_invoice_number`](Self::prepayment_invoice_number).
    #[must_use]
    pub fn final_invoice() -> Self {
        Self::of_kind(InvoiceKind::Final)
    }

    /// A corrective invoice. Name the invoice it modifies with
    /// [`corrected_invoice_number`](Self::corrected_invoice_number).
    #[must_use]
    pub fn corrective() -> Self {
        Self::of_kind(InvoiceKind::Corrective)
    }

    /// A proforma invoice.
    #[must_use]
    pub fn proforma() -> Self {
        Self::of_kind(InvoiceKind::Proforma)
    }

    /// A delivery note.
    #[must_use]
    pub fn delivery_note() -> Self {
        Self::of_kind(InvoiceKind::DeliveryNote)
    }

    fn of_kind(kind: InvoiceKind) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }

    /// What kind of document this is.
    #[must_use]
    pub fn kind(&self) -> InvoiceKind {
        self.kind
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

    /// The date the payment is due.
    #[must_use]
    pub fn payment_due(mut self, payment_due: Date) -> Self {
        self.payment_due = Some(payment_due);
        self
    }

    /// How the document is paid.
    #[must_use]
    pub fn payment_method(mut self, payment_method: PaymentMethod) -> Self {
        self.payment_method = Some(payment_method);
        self
    }

    /// The currency of the amounts.
    #[must_use]
    pub fn currency(mut self, currency: Currency) -> Self {
        self.currency = Some(currency);
        self
    }

    /// The language the document is issued in.
    #[must_use]
    pub fn language(mut self, language: Language) -> Self {
        self.language = Some(language);
        self
    }

    /// A comment printed on the document.
    #[must_use]
    pub fn comment(mut self, comment: impl Into<String>) -> Self {
        self.comment = Some(comment.into());
        self
    }

    /// The bank whose exchange rate the document uses.
    #[must_use]
    pub fn exchange_bank(mut self, exchange_bank: impl Into<String>) -> Self {
        self.exchange_bank = Some(exchange_bank.into());
        self
    }

    /// The exchange rate of the currency.
    #[must_use]
    pub fn exchange_rate(mut self, exchange_rate: impl Into<Decimal>) -> Self {
        self.exchange_rate = Some(exchange_rate.into());
        self
    }

    /// The number of the order the document belongs to.
    #[must_use]
    pub fn order_number(mut self, order_number: impl Into<String>) -> Self {
        self.order_number = Some(order_number.into());
        self
    }

    /// The number of the proforma invoice the document follows.
    #[must_use]
    pub fn proforma_number(mut self, proforma_number: impl Into<String>) -> Self {
        self.proforma_number = Some(proforma_number.into());
        self
    }

    /// The number of the prepayment invoice a final invoice closes.
    #[must_use]
    pub fn prepayment_invoice_number(
        mut self,
        prepayment_invoice_number: impl Into<String>,
    ) -> Self {
        self.prepayment_invoice_number = Some(prepayment_invoice_number.into());
        self
    }

    /// The number of the invoice a corrective invoice modifies.
    #[must_use]
    pub fn corrected_invoice_number(mut self, corrected_invoice_number: impl Into<String>) -> Self {
        self.corrected_invoice_number = Some(corrected_invoice_number.into());
        self
    }

    /// The file name of an extra logo, uploaded to the szamlazz.hu account.
    #[must_use]
    pub fn extra_logo(mut self, extra_logo: impl Into<String>) -> Self {
        self.extra_logo = Some(extra_logo.into());
        self
    }

    /// The prefix of the document number.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// A correction of the amount to pay. Zero is not sent.
    #[must_use]
    pub fn correction_to_pay(mut self, correction_to_pay: impl Into<Decimal>) -> Self {
        self.correction_to_pay = Some(correction_to_pay.into());
        self
    }

    /// Whether the document is already paid.
    #[must_use]
    pub fn paid(mut self, paid: bool) -> Self {
        self.paid = paid;
        self
    }

    /// Whether the buyer is an EU taxpayer outside Hungary.
    #[must_use]
    pub fn eu_vat(mut self, eu_vat: bool) -> Self {
        self.eu_vat = eu_vat;
        self
    }

    /// The layout of the invoice image.
    #[must_use]
    pub fn template(mut self, template: InvoiceTemplate) -> Self {
        self.template = Some(template);
        self
    }

    /// Whether szamlazz.hu only renders a preview PDF instead of issuing the document.
    #[must_use]
    pub fn preview_pdf(mut self, preview_pdf: bool) -> Self {
        self.preview_pdf = preview_pdf;
        self
    }

    /// Whether the invoice image shows simplified items. Delivery notes and corrective invoices
    /// cannot have them.
    #[must_use]
    pub fn simple_items(mut self, simple_items: bool) -> Self {
        self.simple_items = simple_items;
        self
    }

    /// The seller's details the document overrides.
    #[must_use]
    pub fn seller(mut self, seller: Seller) -> Self {
        self.seller = Some(seller);
        self
    }

    /// The buyer the document is issued to.
    #[must_use]
    pub fn buyer(mut self, buyer: Buyer) -> Self {
        self.buyer = Some(buyer);
        self
    }

    /// The waybill to print for the document.
    #[must_use]
    pub fn waybill(mut self, waybill: Waybill) -> Self {
        self.waybill = Some(waybill);
        self
    }

    /// Adds a line to the document.
    #[must_use]
    pub fn item(mut self, item: InvoiceItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds lines to the document.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = InvoiceItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Attaches a file, which szamlazz.hu sends to the buyer along with the invoice
    /// notification email. A file on disk is read when the request is sent.
    #[must_use]
    pub fn attachment(mut self, attachment: Attachment) -> Self {
        self.attachments.push(attachment);
        self
    }

    /// The files attached to the document.
    pub(crate) fn attachments(&self) -> &[Attachment] {
        &self.attachments
    }

    /// Checks what szamlazz.hu would refuse and the SDK stops before sending.
    pub(crate) fn validate(&self) -> Result<(), Error> {
        if self.attachments.len() > Self::ATTACHMENTS_LIMIT {
            return Err(Error::TooManyAttachments);
        }

        let without_simple_items = matches!(
            self.kind,
            InvoiceKind::DeliveryNote | InvoiceKind::Corrective
        );

        if self.simple_items && without_simple_items {
            return Err(Error::SimpleItemsNotAllowed);
        }

        Ok(())
    }

    /// Writes the `fejlec`, `elado`, `vevo`, `fuvarlevel` and `tetelek` elements, in the order
    /// the agent XSD fixes.
    pub(crate) fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("fejlec", |xml| self.write_header(xml));

        // The agent XSD requires the `elado` element, even when the seller overrides nothing.
        match &self.seller {
            Some(seller) => seller.write_xml(xml),
            None => xml.element("elado", |_| {}),
        }

        if let Some(buyer) = &self.buyer {
            buyer.write_xml(xml);
        }

        if let Some(waybill) = &self.waybill {
            waybill.write_xml(xml);
        }

        if !self.items.is_empty() {
            xml.element("tetelek", |xml| {
                for item in &self.items {
                    item.write_xml(xml);
                }
            });
        }
    }

    fn write_header(&self, xml: &mut XmlWriter) {
        xml.optional("keltDatum", self.issue_date);
        xml.optional("teljesitesDatum", self.fulfillment_date);
        xml.optional("fizetesiHataridoDatum", self.payment_due);
        xml.optional("fizmod", self.payment_method.as_ref());
        xml.optional("penznem", self.currency);
        xml.optional("szamlaNyelve", self.language);
        xml.optional("megjegyzes", self.comment.as_deref());
        xml.optional("arfolyamBank", self.exchange_bank.as_deref());
        xml.optional(
            "arfolyam",
            self.exchange_rate.as_ref().map(Decimal::normalized),
        );
        xml.optional("rendelesSzam", self.order_number.as_deref());
        xml.optional("dijbekeroSzamlaszam", self.proforma_number.as_deref());
        xml.flag("elolegszamla", self.kind == InvoiceKind::Prepayment);
        xml.flag("vegszamla", self.kind == InvoiceKind::Final);
        xml.optional(
            "elolegSzamlaszam",
            self.prepayment_invoice_number.as_deref(),
        );
        xml.flag("helyesbitoszamla", self.kind == InvoiceKind::Corrective);
        xml.optional(
            "helyesbitettSzamlaszam",
            self.corrected_invoice_number.as_deref(),
        );
        xml.flag("dijbekero", self.kind == InvoiceKind::Proforma);
        xml.flag("szallitolevel", self.kind == InvoiceKind::DeliveryNote);
        xml.optional("logoExtra", self.extra_logo.as_deref());
        xml.optional("szamlaszamElotag", self.prefix.as_deref());
        xml.optional(
            "fizetendoKorrekcio",
            self.correction_to_pay
                .as_ref()
                .filter(|correction| !correction.is_zero())
                .map(Decimal::normalized),
        );
        xml.flag("fizetve", self.paid);
        xml.text("eusAfa", self.eu_vat);
        xml.optional("szamlaSablon", self.template);
        xml.flag("elonezetpdf", self.preview_pdf);
        xml.flag("simpleItems", self.simple_items);
    }
}
