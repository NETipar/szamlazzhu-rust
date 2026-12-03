use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::PaymentMethod;
use crate::error::Error;
use crate::xml::XmlWriter;

/// The payments recorded on an invoice.
#[derive(Debug, Clone)]
pub struct InvoicePayment {
    invoice_number: String,
    additive: bool,
    credit_notes: Vec<InvoiceCreditNote>,
}

impl InvoicePayment {
    /// The most credit notes szamlazz.hu takes in one request.
    pub const CREDIT_NOTES_LIMIT: usize = 5;

    /// Payments of the invoice with the given number. They are added to the ones szamlazz.hu
    /// already holds, unless [`additive`](Self::additive) says otherwise.
    #[must_use]
    pub fn new(invoice_number: impl Into<String>) -> Self {
        Self {
            invoice_number: invoice_number.into(),
            additive: true,
            credit_notes: Vec::new(),
        }
    }

    /// Whether the payments are added to the ones szamlazz.hu already holds for the invoice.
    /// When not, they replace those.
    #[must_use]
    pub fn additive(mut self, additive: bool) -> Self {
        self.additive = additive;
        self
    }

    /// Adds a payment.
    #[must_use]
    pub fn credit_note(mut self, credit_note: InvoiceCreditNote) -> Self {
        self.credit_notes.push(credit_note);
        self
    }

    pub(crate) fn invoice_number(&self) -> &str {
        &self.invoice_number
    }

    pub(crate) fn is_additive(&self) -> bool {
        self.additive
    }

    /// Checks what szamlazz.hu would refuse.
    pub(crate) fn validate(&self) -> Result<(), Error> {
        if self.credit_notes.len() > Self::CREDIT_NOTES_LIMIT {
            return Err(Error::TooManyCreditNotes);
        }

        Ok(())
    }

    /// Writes a `kifizetes` element for each payment.
    pub(crate) fn write_xml(&self, xml: &mut XmlWriter) {
        for credit_note in &self.credit_notes {
            credit_note.write_xml(xml);
        }
    }
}

/// One payment of an invoice.
#[derive(Debug, Clone)]
pub struct InvoiceCreditNote {
    date: Date,
    payment_method: PaymentMethod,
    amount: Decimal,
    description: Option<String>,
}

impl InvoiceCreditNote {
    /// A payment of the given amount on the given day, by bank transfer unless
    /// [`payment_method`](Self::payment_method) says otherwise.
    #[must_use]
    pub fn new(date: Date, amount: impl Into<Decimal>) -> Self {
        Self {
            date,
            payment_method: PaymentMethod::BankTransfer,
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
            xml.text("datum", self.date);
            xml.text("jogcim", &self.payment_method);

            if !self.amount.is_zero() {
                xml.text("osszeg", self.amount.round(2).with_scale(2));
            }

            xml.optional("leiras", self.description.as_deref());
        });
    }
}
