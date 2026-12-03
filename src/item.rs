use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::VatRate;
use crate::xml::{self, XmlWriter};

/// One line of an invoice.
///
/// szamlazz.hu does not calculate: send the net price, the VAT amount and the gross amount
/// along with the quantity and the unit price.
#[derive(Debug, Clone, Default)]
pub struct InvoiceItem {
    name: Option<String>,
    id: Option<String>,
    quantity: Option<Decimal>,
    quantity_unit: Option<String>,
    net_unit_price: Option<Decimal>,
    vat: Option<VatRate>,
    net_price: Option<Decimal>,
    vat_amount: Option<Decimal>,
    gross_amount: Option<Decimal>,
    comment: Option<String>,
    ledger: Option<InvoiceItemLedger>,
    data_deletion_code: Option<i32>,
}

impl InvoiceItem {
    /// An item without any detail.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The name of the product or service.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The item's identifier in the seller's records.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The quantity.
    #[must_use]
    pub fn quantity(mut self, quantity: impl Into<Decimal>) -> Self {
        self.quantity = Some(quantity.into());
        self
    }

    /// The unit the quantity is measured in.
    #[must_use]
    pub fn quantity_unit(mut self, quantity_unit: impl Into<String>) -> Self {
        self.quantity_unit = Some(quantity_unit.into());
        self
    }

    /// The net price of one unit.
    #[must_use]
    pub fn net_unit_price(mut self, net_unit_price: impl Into<Decimal>) -> Self {
        self.net_unit_price = Some(net_unit_price.into());
        self
    }

    /// The VAT rate.
    #[must_use]
    pub fn vat(mut self, vat: VatRate) -> Self {
        self.vat = Some(vat);
        self
    }

    /// The net price of the line.
    #[must_use]
    pub fn net_price(mut self, net_price: impl Into<Decimal>) -> Self {
        self.net_price = Some(net_price.into());
        self
    }

    /// The VAT amount of the line.
    #[must_use]
    pub fn vat_amount(mut self, vat_amount: impl Into<Decimal>) -> Self {
        self.vat_amount = Some(vat_amount.into());
        self
    }

    /// The gross amount of the line.
    #[must_use]
    pub fn gross_amount(mut self, gross_amount: impl Into<Decimal>) -> Self {
        self.gross_amount = Some(gross_amount.into());
        self
    }

    /// A comment printed under the line.
    #[must_use]
    pub fn comment(mut self, comment: impl Into<String>) -> Self {
        self.comment = Some(comment.into());
        self
    }

    /// The line's ledger details.
    #[must_use]
    pub fn ledger(mut self, ledger: InvoiceItemLedger) -> Self {
        self.ledger = Some(ledger);
        self
    }

    /// The Számla Agent's `torloKod` code for the line.
    #[must_use]
    pub fn data_deletion_code(mut self, data_deletion_code: i32) -> Self {
        self.data_deletion_code = Some(data_deletion_code);
        self
    }

    /// Writes a `tetel` element. The name, the quantity, the VAT rate and the amounts are
    /// always there, empty when unset.
    pub(crate) fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("tetel", |xml| {
            xml.text("megnevezes", self.name.as_deref().unwrap_or_default());
            xml.optional("azonosito", self.id.as_deref());
            xml.text("mennyiseg", xml::amount(self.quantity.as_ref()));
            xml.text(
                "mennyisegiEgyseg",
                self.quantity_unit.as_deref().unwrap_or_default(),
            );
            xml.text("nettoEgysegar", xml::amount(self.net_unit_price.as_ref()));
            xml.text(
                "afakulcs",
                self.vat.as_ref().map_or_default(ToString::to_string),
            );
            xml.text("nettoErtek", xml::amount(self.net_price.as_ref()));
            xml.text("afaErtek", xml::amount(self.vat_amount.as_ref()));
            xml.text("bruttoErtek", xml::amount(self.gross_amount.as_ref()));
            xml.optional("megjegyzes", self.comment.as_deref());

            if let Some(ledger) = &self.ledger {
                ledger.write_xml(xml);
            }

            xml.optional("torloKod", self.data_deletion_code);
        });
    }
}

/// The ledger details of an invoice line, for the accounting export.
#[derive(Debug, Clone, Default)]
pub struct InvoiceItemLedger {
    economic_event_type: Option<String>,
    vat_economic_event_type: Option<String>,
    revenue_ledger_number: Option<String>,
    vat_ledger_number: Option<String>,
    settlement_period_start: Option<Date>,
    settlement_period_end: Option<Date>,
}

impl InvoiceItemLedger {
    /// Ledger details without any value.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The economic event the line belongs to.
    #[must_use]
    pub fn economic_event_type(mut self, economic_event_type: impl Into<String>) -> Self {
        self.economic_event_type = Some(economic_event_type.into());
        self
    }

    /// The economic event the line's VAT belongs to.
    #[must_use]
    pub fn vat_economic_event_type(mut self, vat_economic_event_type: impl Into<String>) -> Self {
        self.vat_economic_event_type = Some(vat_economic_event_type.into());
        self
    }

    /// The revenue ledger account number.
    #[must_use]
    pub fn revenue_ledger_number(mut self, revenue_ledger_number: impl Into<String>) -> Self {
        self.revenue_ledger_number = Some(revenue_ledger_number.into());
        self
    }

    /// The VAT ledger account number.
    #[must_use]
    pub fn vat_ledger_number(mut self, vat_ledger_number: impl Into<String>) -> Self {
        self.vat_ledger_number = Some(vat_ledger_number.into());
        self
    }

    /// The first day of the settlement period.
    #[must_use]
    pub fn settlement_period_start(mut self, settlement_period_start: Date) -> Self {
        self.settlement_period_start = Some(settlement_period_start);
        self
    }

    /// The last day of the settlement period.
    #[must_use]
    pub fn settlement_period_end(mut self, settlement_period_end: Date) -> Self {
        self.settlement_period_end = Some(settlement_period_end);
        self
    }

    /// Writes the `tetelFokonyv` element.
    fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("tetelFokonyv", |xml| {
            xml.optional("gazdasagiEsem", self.economic_event_type.as_deref());
            xml.optional("gazdasagiEsemAfa", self.vat_economic_event_type.as_deref());
            xml.optional(
                "arbevetelFokonyviSzam",
                self.revenue_ledger_number.as_deref(),
            );
            xml.optional("afaFokonyviSzam", self.vat_ledger_number.as_deref());
            xml.optional("elszDatumTol", self.settlement_period_start);
            xml.optional("elszDatumIg", self.settlement_period_end);
        });
    }
}
