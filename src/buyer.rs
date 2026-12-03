use laravel::time::civil::Date;

use crate::xml::XmlWriter;

/// The buyer a document is issued to.
#[derive(Debug, Clone, Default)]
pub struct Buyer {
    name: Option<String>,
    country: Option<String>,
    zip_code: Option<String>,
    city: Option<String>,
    address: Option<String>,
    email: Option<String>,
    send_email: Option<bool>,
    tax_payer: Option<i32>,
    tax_number: Option<String>,
    group_id: Option<String>,
    tax_number_eu: Option<String>,
    postal_name: Option<String>,
    postal_country: Option<String>,
    postal_zip_code: Option<String>,
    postal_city: Option<String>,
    postal_address: Option<String>,
    ledger: Option<BuyerLedger>,
    id: Option<String>,
    signatory_name: Option<String>,
    phone_number: Option<String>,
    comment: Option<String>,
}

impl Buyer {
    /// A buyer without any detail. szamlazz.hu needs at least the name and the address.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The buyer's name.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The country of the buyer's address.
    #[must_use]
    pub fn country(mut self, country: impl Into<String>) -> Self {
        self.country = Some(country.into());
        self
    }

    /// The postal code of the buyer's address.
    #[must_use]
    pub fn zip_code(mut self, zip_code: impl Into<String>) -> Self {
        self.zip_code = Some(zip_code.into());
        self
    }

    /// The city of the buyer's address.
    #[must_use]
    pub fn city(mut self, city: impl Into<String>) -> Self {
        self.city = Some(city.into());
        self
    }

    /// The street address of the buyer.
    #[must_use]
    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }

    /// The buyer's email address.
    #[must_use]
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    /// Whether szamlazz.hu emails the document to the buyer.
    #[must_use]
    pub fn send_email(mut self, send_email: bool) -> Self {
        self.send_email = Some(send_email);
        self
    }

    /// The Számla Agent's `adoalany` code, which tells what kind of taxpayer the buyer is.
    #[must_use]
    pub fn tax_payer(mut self, tax_payer: i32) -> Self {
        self.tax_payer = Some(tax_payer);
        self
    }

    /// The buyer's tax number.
    #[must_use]
    pub fn tax_number(mut self, tax_number: impl Into<String>) -> Self {
        self.tax_number = Some(tax_number.into());
        self
    }

    /// The buyer's group identification number.
    #[must_use]
    pub fn group_id(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = Some(group_id.into());
        self
    }

    /// The buyer's EU tax number.
    #[must_use]
    pub fn tax_number_eu(mut self, tax_number_eu: impl Into<String>) -> Self {
        self.tax_number_eu = Some(tax_number_eu.into());
        self
    }

    /// The name on the postal address.
    #[must_use]
    pub fn postal_name(mut self, postal_name: impl Into<String>) -> Self {
        self.postal_name = Some(postal_name.into());
        self
    }

    /// The country of the postal address.
    #[must_use]
    pub fn postal_country(mut self, postal_country: impl Into<String>) -> Self {
        self.postal_country = Some(postal_country.into());
        self
    }

    /// The postal code of the postal address.
    #[must_use]
    pub fn postal_zip_code(mut self, postal_zip_code: impl Into<String>) -> Self {
        self.postal_zip_code = Some(postal_zip_code.into());
        self
    }

    /// The city of the postal address.
    #[must_use]
    pub fn postal_city(mut self, postal_city: impl Into<String>) -> Self {
        self.postal_city = Some(postal_city.into());
        self
    }

    /// The street of the postal address.
    #[must_use]
    pub fn postal_address(mut self, postal_address: impl Into<String>) -> Self {
        self.postal_address = Some(postal_address.into());
        self
    }

    /// The buyer's ledger details.
    #[must_use]
    pub fn ledger(mut self, ledger: BuyerLedger) -> Self {
        self.ledger = Some(ledger);
        self
    }

    /// The buyer's identifier in the seller's records.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The name of the person who signs the document for the buyer.
    #[must_use]
    pub fn signatory_name(mut self, signatory_name: impl Into<String>) -> Self {
        self.signatory_name = Some(signatory_name.into());
        self
    }

    /// The buyer's phone number.
    #[must_use]
    pub fn phone_number(mut self, phone_number: impl Into<String>) -> Self {
        self.phone_number = Some(phone_number.into());
        self
    }

    /// A comment about the buyer.
    #[must_use]
    pub fn comment(mut self, comment: impl Into<String>) -> Self {
        self.comment = Some(comment.into());
        self
    }

    /// Writes the `vevo` element. The name and the address parts are always there, empty when
    /// unset.
    pub(crate) fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("vevo", |xml| {
            xml.text("nev", self.name.as_deref().unwrap_or_default());
            xml.text("orszag", self.country.as_deref().unwrap_or_default());
            xml.text("irsz", self.zip_code.as_deref().unwrap_or_default());
            xml.text("telepules", self.city.as_deref().unwrap_or_default());
            xml.text("cim", self.address.as_deref().unwrap_or_default());
            xml.optional("email", self.email.as_deref());
            xml.optional("sendEmail", self.send_email);
            xml.optional("adoalany", self.tax_payer);
            xml.optional("adoszam", self.tax_number.as_deref());
            xml.optional("csoportazonosito", self.group_id.as_deref());
            xml.optional("adoszamEU", self.tax_number_eu.as_deref());
            xml.optional("postazasiNev", self.postal_name.as_deref());
            xml.optional("postazasiOrszag", self.postal_country.as_deref());
            xml.optional("postazasiIrsz", self.postal_zip_code.as_deref());
            xml.optional("postazasiTelepules", self.postal_city.as_deref());
            xml.optional("postazasiCim", self.postal_address.as_deref());

            if let Some(ledger) = &self.ledger {
                ledger.write_xml(xml);
            }

            xml.optional("azonosito", self.id.as_deref());
            xml.optional("alairoNeve", self.signatory_name.as_deref());
            xml.optional("telefonszam", self.phone_number.as_deref());
            xml.optional("megjegyzes", self.comment.as_deref());
        });
    }
}

/// The ledger details of a buyer, for the accounting export.
#[derive(Debug, Clone, Default)]
pub struct BuyerLedger {
    booking_date: Option<Date>,
    buyer_id: Option<String>,
    ledger_number: Option<String>,
    continued_fulfillment: Option<bool>,
    settlement_period_start: Option<Date>,
    settlement_period_end: Option<Date>,
}

impl BuyerLedger {
    /// Ledger details without any value.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The booking date.
    #[must_use]
    pub fn booking_date(mut self, booking_date: Date) -> Self {
        self.booking_date = Some(booking_date);
        self
    }

    /// The buyer's identifier in the ledger.
    #[must_use]
    pub fn buyer_id(mut self, buyer_id: impl Into<String>) -> Self {
        self.buyer_id = Some(buyer_id.into());
        self
    }

    /// The buyer's ledger account number.
    #[must_use]
    pub fn ledger_number(mut self, ledger_number: impl Into<String>) -> Self {
        self.ledger_number = Some(ledger_number.into());
        self
    }

    /// Whether the document belongs to a continued fulfillment.
    #[must_use]
    pub fn continued_fulfillment(mut self, continued_fulfillment: bool) -> Self {
        self.continued_fulfillment = Some(continued_fulfillment);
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

    /// Writes the `vevoFokonyv` element.
    fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("vevoFokonyv", |xml| {
            xml.optional("konyvelesDatum", self.booking_date);
            xml.optional("vevoAzonosito", self.buyer_id.as_deref());
            xml.optional("vevoFokonyviSzam", self.ledger_number.as_deref());
            xml.optional("folyamatosTelj", self.continued_fulfillment);
            xml.optional("elszDatumTol", self.settlement_period_start);
            xml.optional("elszDatumIg", self.settlement_period_end);
        });
    }
}
