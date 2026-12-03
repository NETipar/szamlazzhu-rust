//! Every request is compared with the XML the PHP package sends for the same document. The
//! fixtures come from `tests/fixtures/generate.php`, which has a scenario for each test here.

use laravel::numeric::Decimal;
use laravel::time::civil::date;

use super::{InvoiceSettings, invoice_xml};
use crate::error::Error;
use crate::{
    Buyer, BuyerLedger, Currency, Invoice, InvoiceItem, InvoiceItemLedger, InvoiceTemplate,
    Language, MplWaybill, PaymentMethod, PppWaybill, Seller, SprinterWaybill, TransoflexWaybill,
    VatRate, Waybill,
};

/// The XML the PHP package sends in the scenario of the given name.
macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("../../tests/fixtures/requests/", $name, ".xml"))
    };
}

const SETTINGS: InvoiceSettings<'static> = InvoiceSettings {
    api_key: "test-api-key",
    download_pdf: true,
    response_version: 1,
    aggregator: "",
};

fn decimal(text: &str) -> Decimal {
    text.parse().expect("a decimal")
}

fn simple_buyer() -> Buyer {
    Buyer::new()
        .name("Vevő Kft.")
        .zip_code("1011")
        .city("Budapest")
        .address("Fő utca 1.")
}

fn simple_item() -> InvoiceItem {
    InvoiceItem::new()
        .name("Tanácsadás")
        .quantity(1)
        .quantity_unit("óra")
        .net_unit_price(10000)
        .vat(VatRate::percent(27))
        .net_price(10000)
        .vat_amount(2700)
        .gross_amount(12700)
}

/// Asserts that the invoice is sent as the fixture: the same elements with the same text, in the
/// same order.
#[track_caller]
fn assert_sent_as(invoice: &Invoice, fixture: &str) {
    assert_sent_with(&SETTINGS, invoice, fixture);
}

#[track_caller]
fn assert_sent_with(settings: &InvoiceSettings<'_>, invoice: &Invoice, fixture: &str) {
    let xml = invoice_xml(settings, invoice).expect("the request is built");

    assert_eq!(outline(&xml), outline(fixture), "the request was:\n{xml}");
}

/// The document as one line per element and attribute, in document order. Indentation and the
/// choice between CDATA and escaped text do not show in it.
fn outline(xml: &str) -> Vec<String> {
    let document = roxmltree::Document::parse(xml).expect("well-formed XML");
    let mut lines = Vec::new();

    outline_element(document.root_element(), "", &mut lines);

    lines
}

fn outline_element(element: roxmltree::Node<'_, '_>, parent: &str, lines: &mut Vec<String>) {
    let tag = element.tag_name();
    let path = format!("{parent}/{}", tag.name());
    let namespace = tag.namespace().unwrap_or_default();

    for attribute in element.attributes() {
        lines.push(format!(
            "{path} @{{{}}}{} = {}",
            attribute.namespace().unwrap_or_default(),
            attribute.name(),
            attribute.value()
        ));
    }

    let children: Vec<_> = element
        .children()
        .filter(roxmltree::Node::is_element)
        .collect();

    if children.is_empty() {
        let text = element.text().unwrap_or_default();

        lines.push(format!("{path} {{{namespace}}} = {text}"));
    } else {
        lines.push(format!("{path} {{{namespace}}}"));

        for child in children {
            outline_element(child, &path, lines);
        }
    }
}

#[test]
fn the_outline_tells_documents_apart_by_order_and_text_only() {
    let reference = outline("<a><b>1 &amp; 2</b><c/></a>");

    assert_eq!(
        reference,
        outline("<a>\n  <b><![CDATA[1 & 2]]></b>\n  <c></c>\n</a>")
    );
    assert_ne!(reference, outline("<a><c/><b>1 &amp; 2</b></a>"));
    assert_ne!(reference, outline("<a><b>1 &amp; 3</b><c/></a>"));
    assert_ne!(
        reference,
        outline(r#"<a xmlns="urn:x"><b>1 &amp; 2</b><c/></a>"#)
    );
}

#[test]
fn invoice_minimal() {
    assert_sent_as(&Invoice::new(), fixture!("invoice_minimal"));
}

#[test]
fn invoice_full() {
    let invoice = Invoice::new()
        .issue_date(date(2026, 2, 9))
        .fulfillment_date(date(2026, 2, 10))
        .payment_due(date(2026, 2, 17))
        .payment_method(PaymentMethod::BankTransfer)
        .currency(Currency::Eur)
        .language(Language::English)
        .comment(r#"Megjegyzés & <jel> "idézet""#)
        .exchange_bank("MNB")
        .exchange_rate(decimal("385.5"))
        .order_number("ORDER-1")
        .proforma_number("D-TESZT-1")
        .extra_logo("logo.png")
        .prefix("TESZT")
        .correction_to_pay(-5)
        .paid(true)
        .eu_vat(true)
        .template(InvoiceTemplate::Traditional)
        .preview_pdf(true)
        .simple_items(true)
        .seller(
            Seller::new()
                .bank_name("OTP Bank")
                .bank_account_number("11111111-22222222-33333333")
                .email_reply_to("szamla@example.com")
                .email_subject("Számla értesítő")
                .email_content("Köszönjük a vásárlást!")
                .signatory_name("Eladó Elek"),
        )
        .buyer(
            Buyer::new()
                .name("Vevő Kft.")
                .country("Magyarország")
                .zip_code("1011")
                .city("Budapest")
                .address("Fő utca 1.")
                .email("vevo@example.com")
                .send_email(true)
                .tax_payer(1)
                .tax_number("12345678-1-42")
                .group_id("17780000-5-44")
                .tax_number_eu("HU12345678")
                .postal_name("Vevő Kft. iroda")
                .postal_country("Magyarország")
                .postal_zip_code("1022")
                .postal_city("Budapest")
                .postal_address("Posta utca 2.")
                .ledger(
                    BuyerLedger::new()
                        .booking_date(date(2026, 2, 9))
                        .buyer_id("B-1")
                        .ledger_number("311")
                        .continued_fulfillment(true)
                        .settlement_period_start(date(2026, 2, 1))
                        .settlement_period_end(date(2026, 2, 28)),
                )
                .id("CUST-1")
                .signatory_name("Vevő Vilma")
                .phone_number("+36 1 234 5678")
                .comment("Vevő megjegyzés"),
        )
        .item(
            InvoiceItem::new()
                .name("Termék")
                .id("SKU-1")
                .quantity(2)
                .quantity_unit("db")
                // Trailing zeros are not sent, as the PHP package's floats have none.
                .net_unit_price(decimal("10000.00"))
                .vat(VatRate::percent(27))
                .net_price(20000)
                .vat_amount(5400)
                .gross_amount(25400)
                .comment("Tétel megjegyzés")
                .ledger(
                    InvoiceItemLedger::new()
                        .economic_event_type("ESEMENY")
                        .vat_economic_event_type("AFA-ESEMENY")
                        .revenue_ledger_number("911")
                        .vat_ledger_number("467")
                        .settlement_period_start(date(2026, 2, 1))
                        .settlement_period_end(date(2026, 2, 28)),
                )
                .data_deletion_code(3),
        )
        .item(
            InvoiceItem::new()
                .name("Szolgáltatás")
                .quantity(decimal("1.5"))
                .quantity_unit("óra")
                .net_unit_price(decimal("99.99"))
                .vat(VatRate::Aam)
                .net_price(decimal("149.99"))
                .vat_amount(decimal("0.00"))
                .gross_amount(decimal("149.99")),
        );

    assert_sent_as(&invoice, fixture!("invoice_full"));
}

#[test]
fn invoice_xml_response_settings() {
    let settings = InvoiceSettings {
        api_key: "test-api-key",
        download_pdf: false,
        response_version: 2,
        aggregator: "WooCommerce",
    };

    let invoice = Invoice::new()
        .issue_date(date(2026, 2, 9))
        .payment_method(PaymentMethod::Custom("Stripe".to_owned()))
        .currency(Currency::Huf);

    assert_sent_with(
        &settings,
        &invoice,
        fixture!("invoice_xml_response_settings"),
    );
}

#[test]
fn invoice_empty_parts() {
    let invoice = Invoice::new()
        .seller(Seller::new())
        .buyer(Buyer::new())
        .item(InvoiceItem::new());

    assert_sent_as(&invoice, fixture!("invoice_empty_parts"));
}

#[test]
fn prepayment_invoice() {
    let invoice = Invoice::prepayment()
        .issue_date(date(2026, 2, 9))
        .order_number("ORDER-1")
        .buyer(simple_buyer())
        .item(simple_item());

    assert_sent_as(&invoice, fixture!("prepayment_invoice"));
}

#[test]
fn final_invoice() {
    let invoice = Invoice::final_invoice()
        .issue_date(date(2026, 2, 9))
        .order_number("ORDER-1")
        .prepayment_invoice_number("E-TESZT-2026-1")
        .buyer(simple_buyer())
        .item(simple_item());

    assert_sent_as(&invoice, fixture!("final_invoice"));
}

#[test]
fn corrective_invoice() {
    let invoice = Invoice::corrective()
        .issue_date(date(2026, 2, 9))
        .corrected_invoice_number("E-TESZT-2026-2")
        .buyer(simple_buyer())
        .item(simple_item());

    assert_sent_as(&invoice, fixture!("corrective_invoice"));
}

#[test]
fn proforma() {
    let invoice = Invoice::proforma()
        .issue_date(date(2026, 2, 9))
        .payment_due(date(2026, 2, 17))
        .buyer(simple_buyer())
        .item(simple_item());

    assert_sent_as(&invoice, fixture!("proforma"));
}

#[test]
fn delivery_note() {
    let invoice = Invoice::delivery_note()
        .issue_date(date(2026, 2, 9))
        .buyer(simple_buyer())
        .item(simple_item());

    assert_sent_as(&invoice, fixture!("delivery_note"));
}

#[test]
fn invoice_waybill_mpl() {
    let waybill = Waybill::mpl(
        MplWaybill::new()
            .buyer_code("VEVO-1")
            .weight("2.5")
            .service("K-TEL")
            .insured_value(decimal("1500.5")),
    )
    .destination("Budapest")
    .barcode("1234567890")
    .comment("Törékeny");

    assert_sent_as(
        &Invoice::new().waybill(waybill),
        fixture!("invoice_waybill_mpl"),
    );
}

#[test]
fn invoice_waybill_ppp() {
    let waybill = Waybill::ppp(
        PppWaybill::new()
            .barcode_prefix("PPP")
            .barcode_postfix("001"),
    )
    .destination("Szeged")
    .barcode("2345678901")
    .comment("Csomagpont");

    assert_sent_as(
        &Invoice::new().waybill(waybill),
        fixture!("invoice_waybill_ppp"),
    );
}

#[test]
fn invoice_waybill_sprinter() {
    let waybill = Waybill::sprinter(
        SprinterWaybill::new()
            .id("SPR-1")
            .sender_id("FELADO-1")
            .shipment_zip("4000")
            .packet_number(2)
            .barcode_postfix("002")
            .shipping_time("1 nap"),
    )
    .destination("Debrecen")
    .barcode("3456789012")
    .comment("Reggel");

    assert_sent_as(
        &Invoice::new().waybill(waybill),
        fixture!("invoice_waybill_sprinter"),
    );
}

#[test]
fn invoice_waybill_transoflex() {
    let waybill = Waybill::transoflex(
        TransoflexWaybill::new()
            .id("TOF-1")
            .shipping_id("SHIP-1")
            .packet_number(3)
            .country_code("HU")
            .zip("9000")
            .service("EXPRESS"),
    )
    .destination("Győr")
    .barcode("4567890123")
    .comment("Raklap");

    assert_sent_as(
        &Invoice::new().waybill(waybill),
        fixture!("invoice_waybill_transoflex"),
    );
}

#[test]
fn invoice_waybill_empty() {
    assert_sent_as(
        &Invoice::new().waybill(Waybill::ppp(PppWaybill::new())),
        fixture!("invoice_waybill_empty"),
    );
}

#[test]
fn simple_items_are_refused_on_a_delivery_note_and_a_corrective_invoice() {
    for invoice in [Invoice::delivery_note(), Invoice::corrective()] {
        let error = invoice_xml(&SETTINGS, &invoice.simple_items(true))
            .expect_err("the request is refused");

        assert!(matches!(error, Error::SimpleItemsNotAllowed));
        assert_eq!(
            error.to_string(),
            "Egyszerűsített számlaképet szállítólevél és helyesbítő számla esetén nem lehet \
             használni"
        );
    }
}

#[test]
fn a_character_xml_forbids_is_refused() {
    let invoice = Invoice::new().comment("vezérlő\u{1}karakter");

    let error = invoice_xml(&SETTINGS, &invoice).expect_err("the request is refused");

    assert!(matches!(&error, Error::XmlNotValid { element } if element == "megjegyzes"));
}

#[test]
fn a_zero_correction_to_pay_is_not_sent() {
    let invoice = Invoice::new().correction_to_pay(0);

    assert_sent_as(&invoice, fixture!("invoice_minimal"));
}
