use laravel::numeric::Decimal;

use crate::xml::XmlWriter;

/// The waybill szamlazz.hu prints for an invoice, for one of the carriers it supports.
///
/// Build it from the carrier's details, such as `Waybill::mpl(MplWaybill::new())`.
#[derive(Debug, Clone)]
pub struct Waybill {
    destination: Option<String>,
    barcode: Option<String>,
    comment: Option<String>,
    carrier: Carrier,
}

#[derive(Debug, Clone)]
enum Carrier {
    Mpl(MplWaybill),
    Ppp(PppWaybill),
    Sprinter(SprinterWaybill),
    Transoflex(TransoflexWaybill),
}

impl Waybill {
    /// A waybill for MPL, the Hungarian postal service.
    #[must_use]
    pub fn mpl(details: MplWaybill) -> Self {
        Self::new(Carrier::Mpl(details))
    }

    /// A waybill for Pick Pack Pont.
    #[must_use]
    pub fn ppp(details: PppWaybill) -> Self {
        Self::new(Carrier::Ppp(details))
    }

    /// A waybill for Sprinter.
    #[must_use]
    pub fn sprinter(details: SprinterWaybill) -> Self {
        Self::new(Carrier::Sprinter(details))
    }

    /// A waybill for Transoflex.
    #[must_use]
    pub fn transoflex(details: TransoflexWaybill) -> Self {
        Self::new(Carrier::Transoflex(details))
    }

    fn new(carrier: Carrier) -> Self {
        Self {
            destination: None,
            barcode: None,
            comment: None,
            carrier,
        }
    }

    /// Where the parcel goes.
    #[must_use]
    pub fn destination(mut self, destination: impl Into<String>) -> Self {
        self.destination = Some(destination.into());
        self
    }

    /// The barcode of the parcel.
    #[must_use]
    pub fn barcode(mut self, barcode: impl Into<String>) -> Self {
        self.barcode = Some(barcode.into());
        self
    }

    /// A comment for the carrier.
    #[must_use]
    pub fn comment(mut self, comment: impl Into<String>) -> Self {
        self.comment = Some(comment.into());
        self
    }

    /// Writes the `fuvarlevel` element: the shared details, then the carrier's own element.
    pub(crate) fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("fuvarlevel", |xml| {
            xml.optional("uticel", self.destination.as_deref());
            xml.text("futarSzolgalat", self.carrier.name());
            xml.optional("vonalkod", self.barcode.as_deref());
            xml.optional("megjegyzes", self.comment.as_deref());

            match &self.carrier {
                Carrier::Mpl(details) => details.write_xml(xml, self.barcode.as_deref()),
                Carrier::Ppp(details) => details.write_xml(xml),
                Carrier::Sprinter(details) => details.write_xml(xml),
                Carrier::Transoflex(details) => details.write_xml(xml),
            }
        });
    }
}

impl Carrier {
    /// The carrier's name in the `futarSzolgalat` element.
    fn name(&self) -> &'static str {
        match self {
            Self::Mpl(_) => "MPL",
            Self::Ppp(_) => "PPP",
            Self::Sprinter(_) => "Sprinter",
            Self::Transoflex(_) => "Transoflex",
        }
    }
}

/// The MPL details of a waybill.
#[derive(Debug, Clone, Default)]
pub struct MplWaybill {
    buyer_code: Option<String>,
    weight: Option<String>,
    service: Option<String>,
    insured_value: Option<Decimal>,
}

impl MplWaybill {
    /// MPL details without any value.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The sender's MPL customer code.
    #[must_use]
    pub fn buyer_code(mut self, buyer_code: impl Into<String>) -> Self {
        self.buyer_code = Some(buyer_code.into());
        self
    }

    /// The weight of the parcel.
    #[must_use]
    pub fn weight(mut self, weight: impl Into<String>) -> Self {
        self.weight = Some(weight.into());
        self
    }

    /// The codes of the extra services.
    #[must_use]
    pub fn service(mut self, service: impl Into<String>) -> Self {
        self.service = Some(service.into());
        self
    }

    /// The insured value of the parcel, sent with two decimals.
    #[must_use]
    pub fn insured_value(mut self, insured_value: impl Into<Decimal>) -> Self {
        self.insured_value = Some(insured_value.into());
        self
    }

    /// Writes the `mpl` element. It repeats the waybill's barcode, and its customer code,
    /// barcode and weight are always there, empty when unset.
    fn write_xml(&self, xml: &mut XmlWriter, barcode: Option<&str>) {
        xml.element("mpl", |xml| {
            xml.text("vevokod", self.buyer_code.as_deref().unwrap_or_default());
            xml.text("vonalkod", barcode.unwrap_or_default());
            xml.text("tomeg", self.weight.as_deref().unwrap_or_default());
            xml.optional("kulonszolgaltatasok", self.service.as_deref());
            xml.optional(
                "erteknyilvanitas",
                self.insured_value
                    .as_ref()
                    .map(|value| value.round(2).with_scale(2)),
            );
        });
    }
}

/// The Pick Pack Pont details of a waybill.
#[derive(Debug, Clone, Default)]
pub struct PppWaybill {
    barcode_prefix: Option<String>,
    barcode_postfix: Option<String>,
}

impl PppWaybill {
    /// Pick Pack Pont details without any value.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The prefix of the barcode.
    #[must_use]
    pub fn barcode_prefix(mut self, barcode_prefix: impl Into<String>) -> Self {
        self.barcode_prefix = Some(barcode_prefix.into());
        self
    }

    /// The postfix of the barcode.
    #[must_use]
    pub fn barcode_postfix(mut self, barcode_postfix: impl Into<String>) -> Self {
        self.barcode_postfix = Some(barcode_postfix.into());
        self
    }

    /// Writes the `ppp` element.
    fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("ppp", |xml| {
            xml.optional("vonalkodPrefix", self.barcode_prefix.as_deref());
            xml.optional("vonalkodPostfix", self.barcode_postfix.as_deref());
        });
    }
}

/// The Sprinter details of a waybill.
#[derive(Debug, Clone, Default)]
pub struct SprinterWaybill {
    id: Option<String>,
    sender_id: Option<String>,
    shipment_zip: Option<String>,
    packet_number: Option<i32>,
    barcode_postfix: Option<String>,
    shipping_time: Option<String>,
}

impl SprinterWaybill {
    /// Sprinter details without any value.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The identifier of the shipment.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The sender's Sprinter code.
    #[must_use]
    pub fn sender_id(mut self, sender_id: impl Into<String>) -> Self {
        self.sender_id = Some(sender_id.into());
        self
    }

    /// The routing code of the destination.
    #[must_use]
    pub fn shipment_zip(mut self, shipment_zip: impl Into<String>) -> Self {
        self.shipment_zip = Some(shipment_zip.into());
        self
    }

    /// The number of parcels.
    #[must_use]
    pub fn packet_number(mut self, packet_number: i32) -> Self {
        self.packet_number = Some(packet_number);
        self
    }

    /// The postfix of the barcode.
    #[must_use]
    pub fn barcode_postfix(mut self, barcode_postfix: impl Into<String>) -> Self {
        self.barcode_postfix = Some(barcode_postfix.into());
        self
    }

    /// The delivery time.
    #[must_use]
    pub fn shipping_time(mut self, shipping_time: impl Into<String>) -> Self {
        self.shipping_time = Some(shipping_time.into());
        self
    }

    /// Writes the `sprinter` element.
    fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("sprinter", |xml| {
            xml.optional("azonosito", self.id.as_deref());
            xml.optional("feladokod", self.sender_id.as_deref());
            xml.optional("iranykod", self.shipment_zip.as_deref());
            xml.optional("csomagszam", self.packet_number);
            xml.optional("vonalkodPostfix", self.barcode_postfix.as_deref());
            xml.optional("szallitasiIdo", self.shipping_time.as_deref());
        });
    }
}

/// The Transoflex details of a waybill.
#[derive(Debug, Clone, Default)]
pub struct TransoflexWaybill {
    id: Option<String>,
    shipping_id: Option<String>,
    packet_number: Option<i32>,
    country_code: Option<String>,
    zip: Option<String>,
    service: Option<String>,
}

impl TransoflexWaybill {
    /// Transoflex details without any value.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The identifier of the shipment.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The sender's Transoflex shipping identifier.
    #[must_use]
    pub fn shipping_id(mut self, shipping_id: impl Into<String>) -> Self {
        self.shipping_id = Some(shipping_id.into());
        self
    }

    /// The number of parcels.
    #[must_use]
    pub fn packet_number(mut self, packet_number: i32) -> Self {
        self.packet_number = Some(packet_number);
        self
    }

    /// The country code of the destination.
    #[must_use]
    pub fn country_code(mut self, country_code: impl Into<String>) -> Self {
        self.country_code = Some(country_code.into());
        self
    }

    /// The postal code of the destination.
    #[must_use]
    pub fn zip(mut self, zip: impl Into<String>) -> Self {
        self.zip = Some(zip.into());
        self
    }

    /// The code of the service.
    #[must_use]
    pub fn service(mut self, service: impl Into<String>) -> Self {
        self.service = Some(service.into());
        self
    }

    /// Writes the `tof` element.
    fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("tof", |xml| {
            xml.optional("azonosito", self.id.as_deref());
            xml.optional("shippingID", self.shipping_id.as_deref());
            xml.optional("csomagszam", self.packet_number);
            xml.optional("countryCode", self.country_code.as_deref());
            xml.optional("zip", self.zip.as_deref());
            xml.optional("service", self.service.as_deref());
        });
    }
}
