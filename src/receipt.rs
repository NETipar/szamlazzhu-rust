use laravel::numeric::Decimal;

use crate::error::Error;
use crate::xml::XmlWriter;
use crate::{Currency, PaymentMethod, ReceiptItem};

/// A receipt.
#[derive(Debug, Clone, Default)]
pub struct Receipt {
    call_id: Option<String>,
    prefix: Option<String>,
    payment_method: Option<PaymentMethod>,
    currency: Option<Currency>,
    exchange_rate: Option<Decimal>,
    exchange_bank: Option<String>,
    comment: Option<String>,
    pdf_template: Option<String>,
    buyer_ledger_id: Option<String>,
    order_number: Option<String>,
    items: Vec<ReceiptItem>,
    credit_notes: Vec<ReceiptCreditNote>,
}

impl Receipt {
    /// The most credit notes szamlazz.hu takes on one receipt.
    pub const CREDIT_NOTES_LIMIT: usize = 5;

    /// A receipt without any detail. szamlazz.hu needs at least the prefix, the payment method
    /// and the currency.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An identifier of this request, which makes szamlazz.hu refuse a repeated one.
    #[must_use]
    pub fn call_id(mut self, call_id: impl Into<String>) -> Self {
        self.call_id = Some(call_id.into());
        self
    }

    /// The prefix of the receipt number.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// How the receipt is paid.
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

    /// The exchange rate of the currency.
    #[must_use]
    pub fn exchange_rate(mut self, exchange_rate: impl Into<Decimal>) -> Self {
        self.exchange_rate = Some(exchange_rate.into());
        self
    }

    /// The bank whose exchange rate the receipt uses.
    #[must_use]
    pub fn exchange_bank(mut self, exchange_bank: impl Into<String>) -> Self {
        self.exchange_bank = Some(exchange_bank.into());
        self
    }

    /// A comment printed on the receipt.
    #[must_use]
    pub fn comment(mut self, comment: impl Into<String>) -> Self {
        self.comment = Some(comment.into());
        self
    }

    /// The name of the PDF template.
    #[must_use]
    pub fn pdf_template(mut self, pdf_template: impl Into<String>) -> Self {
        self.pdf_template = Some(pdf_template.into());
        self
    }

    /// The buyer's identifier in the ledger.
    #[must_use]
    pub fn buyer_ledger_id(mut self, buyer_ledger_id: impl Into<String>) -> Self {
        self.buyer_ledger_id = Some(buyer_ledger_id.into());
        self
    }

    /// The number of the order the receipt belongs to.
    #[must_use]
    pub fn order_number(mut self, order_number: impl Into<String>) -> Self {
        self.order_number = Some(order_number.into());
        self
    }

    /// Adds a line to the receipt.
    #[must_use]
    pub fn item(mut self, item: ReceiptItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds lines to the receipt.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = ReceiptItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Adds a payment of the receipt.
    #[must_use]
    pub fn credit_note(mut self, credit_note: ReceiptCreditNote) -> Self {
        self.credit_notes.push(credit_note);
        self
    }

    /// Checks what szamlazz.hu would refuse.
    pub(crate) fn validate(&self) -> Result<(), Error> {
        if self.credit_notes.len() > Self::CREDIT_NOTES_LIMIT {
            return Err(Error::TooManyCreditNotes);
        }

        Ok(())
    }

    /// Writes the `fejlec`, `tetelek` and `kifizetesek` elements, in the order the receipt XSD
    /// fixes.
    pub(crate) fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("fejlec", |xml| {
            xml.optional("hivasAzonosito", self.call_id.as_deref());
            xml.optional("elotag", self.prefix.as_deref());
            xml.optional("fizmod", self.payment_method.as_ref());
            xml.optional("penznem", self.currency);
            xml.optional(
                "devizaarf",
                self.exchange_rate.as_ref().map(Decimal::normalized),
            );
            xml.optional("devizabank", self.exchange_bank.as_deref());
            xml.optional("megjegyzes", self.comment.as_deref());
            xml.optional("pdfSablon", self.pdf_template.as_deref());
            xml.optional("fokonyvVevo", self.buyer_ledger_id.as_deref());
            xml.optional("rendelesSzam", self.order_number.as_deref());
        });

        if !self.items.is_empty() {
            xml.element("tetelek", |xml| {
                for item in &self.items {
                    item.write_xml(xml);
                }
            });
        }

        if !self.credit_notes.is_empty() {
            xml.element("kifizetesek", |xml| {
                for credit_note in &self.credit_notes {
                    credit_note.write_xml(xml);
                }
            });
        }
    }
}

/// One payment of a receipt.
#[derive(Debug, Clone)]
pub struct ReceiptCreditNote {
    payment_method: PaymentMethod,
    amount: Decimal,
    description: Option<String>,
}

impl ReceiptCreditNote {
    /// A payment of the given amount, in cash unless [`payment_method`](Self::payment_method)
    /// says otherwise.
    #[must_use]
    pub fn new(amount: impl Into<Decimal>) -> Self {
        Self {
            payment_method: PaymentMethod::Cash,
            amount: amount.into(),
            description: None,
        }
    }

    /// How the amount was paid.
    #[must_use]
    pub fn payment_method(mut self, payment_method: PaymentMethod) -> Self {
        self.payment_method = payment_method;
        self
    }

    /// A description of the payment.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Writes the `kifizetes` element. The amount goes with two decimals, and a zero amount is
    /// not sent.
    fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("kifizetes", |xml| {
            xml.text("fizetoeszkoz", &self.payment_method);

            if !self.amount.is_zero() {
                xml.text("osszeg", self.amount.round(2).with_scale(2));
            }

            xml.optional("leiras", self.description.as_deref());
        });
    }
}

/// The reverse (storno) receipt of a receipt.
#[derive(Debug, Clone)]
pub struct ReverseReceipt {
    receipt_number: String,
    pdf_template: Option<String>,
    call_id: Option<String>,
}

impl ReverseReceipt {
    /// The reverse receipt of the receipt with the given number.
    #[must_use]
    pub fn new(receipt_number: impl Into<String>) -> Self {
        Self {
            receipt_number: receipt_number.into(),
            pdf_template: None,
            call_id: None,
        }
    }

    /// The name of the PDF template.
    #[must_use]
    pub fn pdf_template(mut self, pdf_template: impl Into<String>) -> Self {
        self.pdf_template = Some(pdf_template.into());
        self
    }

    /// An identifier of this request, which makes szamlazz.hu refuse a repeated one.
    #[must_use]
    pub fn call_id(mut self, call_id: impl Into<String>) -> Self {
        self.call_id = Some(call_id.into());
        self
    }

    /// Writes the `fejlec` element.
    pub(crate) fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("fejlec", |xml| {
            xml.text("nyugtaszam", &self.receipt_number);
            xml.optional("pdfSablon", self.pdf_template.as_deref());
            xml.optional("hivasAzonosito", self.call_id.as_deref());
        });
    }
}

/// The email szamlazz.hu sends a receipt in.
#[derive(Debug, Clone)]
pub struct ReceiptEmail {
    receipt_number: String,
    to: Option<String>,
    reply_to: Option<String>,
    subject: Option<String>,
    content: Option<String>,
}

impl ReceiptEmail {
    /// An email with the receipt of the given number. Without any other detail, szamlazz.hu
    /// sends it as it sent the receipt last.
    #[must_use]
    pub fn new(receipt_number: impl Into<String>) -> Self {
        Self {
            receipt_number: receipt_number.into(),
            to: None,
            reply_to: None,
            subject: None,
            content: None,
        }
    }

    /// The address the email goes to.
    #[must_use]
    pub fn to(mut self, to: impl Into<String>) -> Self {
        self.to = Some(to.into());
        self
    }

    /// The reply-to address of the email.
    #[must_use]
    pub fn reply_to(mut self, reply_to: impl Into<String>) -> Self {
        self.reply_to = Some(reply_to.into());
        self
    }

    /// The subject of the email.
    #[must_use]
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    /// The text of the email.
    #[must_use]
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Writes the `fejlec` element, and the `emailKuldes` element when the email has a detail
    /// of its own. Empty details are not sent.
    pub(crate) fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("fejlec", |xml| {
            xml.text("nyugtaszam", &self.receipt_number);
        });

        let details = [
            ("email", &self.to),
            ("emailReplyto", &self.reply_to),
            ("emailTargy", &self.subject),
            ("emailSzoveg", &self.content),
        ]
        .map(|(name, value)| (name, value.as_deref().filter(|value| !value.is_empty())));

        if details.iter().any(|(_, value)| value.is_some()) {
            xml.element("emailKuldes", |xml| {
                for (name, value) in details {
                    xml.optional(name, value);
                }
            });
        }
    }
}
