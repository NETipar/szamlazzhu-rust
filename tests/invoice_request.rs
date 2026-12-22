//! The request that creates an invoice. Every document is compared with the XML the PHP package
//! sends for it: the fixture of the test's name holds the PHP package's request.

mod common;

use laravel::http::Method;
use laravel::http::client;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use netipar_szamlazzhu::{
    Buyer, BuyerLedger, Currency, Error, Invoice, InvoiceItem, InvoiceItemLedger, InvoiceTemplate,
    Language, MplWaybill, PaymentMethod, PppWaybill, Seller, SprinterWaybill, TransoflexWaybill,
    VatRate, Waybill,
};

/// The form field the Számla Agent reads an invoice request from.
const FIELD: &str = "action-xmlagentxmlfile";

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

/// Fills in every part the agent XSD requires, as the fixtures of the complete documents do.
fn complete(invoice: Invoice) -> Invoice {
    invoice
        .issue_date(date(2026, 2, 9))
        .fulfillment_date(date(2026, 2, 9))
        .payment_due(date(2026, 2, 17))
        .payment_method(PaymentMethod::BankTransfer)
        .currency(Currency::Huf)
        .language(Language::Hungarian)
        .seller(Seller::new())
        .buyer(simple_buyer())
        .item(simple_item())
}

/// An application whose settings ask for an XML answer without a PDF, through an aggregator.
fn xml_response_settings() -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_DOWNLOAD_PDF", "false")
        .with_env("SZAMLAZZHU_RESPONSE_TYPE", "2")
        .with_env("SZAMLAZZHU_AGGREGATOR", "WooCommerce")
        .create()
}

/// Asserts that the client sends the invoice as the fixture of the given name.
async fn assert_sent_as(app: &Application, invoice: &Invoice, fixture: &str) {
    let http = common::fake_agent(common::created());

    common::generate_invoice(app, invoice)
        .await
        .expect("the invoice is created");

    let xml = common::request_xml(&common::sent_request(&http), FIELD);

    common::assert_same_xml(&xml, &common::fixture(fixture));
}

#[laravel::test(app = common::create)]
async fn the_request_is_posted_to_the_agent_with_its_headers(app: Application) {
    let http = common::fake_agent(common::created());

    common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    let request = common::sent_request(&http);

    assert_eq!(request.method(), Method::POST);
    assert_eq!(request.url(), "https://www.szamlazz.hu/szamla/");
    assert!(request.has_header("charset", "UTF-8"));
    assert!(request.has_header("API", "2.0"));
    assert!(request.has_header(
        "user-agent",
        concat!("netipar-szamlazzhu/", env!("CARGO_PKG_VERSION"))
    ));
}

#[laravel::test(app = common::create)]
async fn invoice_minimal(app: Application) {
    assert_sent_as(&app, &Invoice::new(), "invoice_minimal").await;
}

#[laravel::test(app = common::create)]
async fn invoice_full(app: Application) {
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

    assert_sent_as(&app, &invoice, "invoice_full").await;
}

#[laravel::test(app = xml_response_settings)]
async fn invoice_xml_response_settings(app: Application) {
    let http = common::fake_agent(
        client::response()
            .header("szlahu_szamlaszam", "E-TESZT-2026-001")
            .body(r#"<?xml version="1.0" encoding="UTF-8"?><xmlszamlavalasz><sikeres>true</sikeres></xmlszamlavalasz>"#),
    );

    let invoice = Invoice::new()
        .issue_date(date(2026, 2, 9))
        .payment_method(PaymentMethod::Custom("Stripe".to_owned()))
        .currency(Currency::Huf);

    common::generate_invoice(&app, &invoice)
        .await
        .expect("the invoice is created");

    let xml = common::request_xml(&common::sent_request(&http), FIELD);

    common::assert_same_xml(&xml, &common::fixture("invoice_xml_response_settings"));
}

#[laravel::test(app = common::create)]
async fn invoice_empty_parts(app: Application) {
    let invoice = Invoice::new()
        .seller(Seller::new())
        .buyer(Buyer::new())
        .item(InvoiceItem::new());

    assert_sent_as(&app, &invoice, "invoice_empty_parts").await;
}

#[laravel::test(app = common::create)]
async fn prepayment_invoice(app: Application) {
    let invoice = complete(Invoice::prepayment()).order_number("ORDER-1");

    assert_sent_as(&app, &invoice, "prepayment_invoice").await;
}

#[laravel::test(app = common::create)]
async fn final_invoice(app: Application) {
    let invoice = complete(Invoice::final_invoice())
        .order_number("ORDER-1")
        .prepayment_invoice_number("E-TESZT-2026-1");

    assert_sent_as(&app, &invoice, "final_invoice").await;
}

#[laravel::test(app = common::create)]
async fn corrective_invoice(app: Application) {
    let invoice = complete(Invoice::corrective()).corrected_invoice_number("E-TESZT-2026-2");

    assert_sent_as(&app, &invoice, "corrective_invoice").await;
}

#[laravel::test(app = common::create)]
async fn proforma(app: Application) {
    assert_sent_as(&app, &complete(Invoice::proforma()), "proforma").await;
}

#[laravel::test(app = common::create)]
async fn delivery_note(app: Application) {
    assert_sent_as(&app, &complete(Invoice::delivery_note()), "delivery_note").await;
}

#[laravel::test(app = common::create)]
async fn invoice_waybill_mpl(app: Application) {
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
        &app,
        &complete(Invoice::new()).waybill(waybill),
        "invoice_waybill_mpl",
    )
    .await;
}

#[laravel::test(app = common::create)]
async fn invoice_waybill_ppp(app: Application) {
    let waybill = Waybill::ppp(
        PppWaybill::new()
            .barcode_prefix("PPP")
            .barcode_postfix("001"),
    )
    .destination("Szeged")
    .barcode("2345678901")
    .comment("Csomagpont");

    assert_sent_as(
        &app,
        &complete(Invoice::new()).waybill(waybill),
        "invoice_waybill_ppp",
    )
    .await;
}

#[laravel::test(app = common::create)]
async fn invoice_waybill_sprinter(app: Application) {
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
        &app,
        &complete(Invoice::new()).waybill(waybill),
        "invoice_waybill_sprinter",
    )
    .await;
}

#[laravel::test(app = common::create)]
async fn invoice_waybill_transoflex(app: Application) {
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
        &app,
        &complete(Invoice::new()).waybill(waybill),
        "invoice_waybill_transoflex",
    )
    .await;
}

#[laravel::test(app = common::create)]
async fn invoice_waybill_empty(app: Application) {
    let invoice = complete(Invoice::new()).waybill(Waybill::ppp(PppWaybill::new()));

    assert_sent_as(&app, &invoice, "invoice_waybill_empty").await;
}

/// The PHP package formats the insured value with two decimals, a zero one included.
#[laravel::test(app = common::create)]
async fn a_zero_insured_value_keeps_its_two_decimals(app: Application) {
    let http = common::fake_agent(common::created());

    let invoice = Invoice::new().waybill(Waybill::mpl(MplWaybill::new().insured_value(0)));

    common::generate_invoice(&app, &invoice)
        .await
        .expect("the invoice is created");

    let xml = common::sent_xml(&http, FIELD);

    assert!(
        xml.contains("<erteknyilvanitas>0.00</erteknyilvanitas>"),
        "{xml}"
    );
}

/// The PHP package formats the insured value with `number_format()`, which rounds halves away
/// from zero.
#[laravel::test(app = common::create)]
async fn half_a_cent_of_an_insured_value_rounds_away_from_zero(app: Application) {
    let http = common::fake_agent(common::created());

    let invoice = Invoice::new().waybill(Waybill::mpl(
        MplWaybill::new().insured_value(decimal("100.125")),
    ));

    common::generate_invoice(&app, &invoice)
        .await
        .expect("the invoice is created");

    let xml = common::sent_xml(&http, FIELD);

    assert!(
        xml.contains("<erteknyilvanitas>100.13</erteknyilvanitas>"),
        "{xml}"
    );
}

#[laravel::test(app = common::create)]
async fn a_zero_correction_to_pay_is_not_sent(app: Application) {
    let invoice = Invoice::new().correction_to_pay(0);

    assert_sent_as(&app, &invoice, "invoice_minimal").await;
}

#[laravel::test(app = common::create)]
async fn simple_items_are_refused_on_a_delivery_note_and_a_corrective_invoice(app: Application) {
    let http = common::fake_agent(common::created());

    for invoice in [Invoice::delivery_note(), Invoice::corrective()] {
        let error = common::generate_invoice(&app, &invoice.simple_items(true))
            .await
            .expect_err("the document is refused");

        assert!(matches!(error, Error::SimpleItemsNotAllowed));
        assert_eq!(
            error.to_string(),
            "Egyszerűsített számlaképet szállítólevél és helyesbítő számla esetén nem lehet \
             használni"
        );
    }

    http.assert_nothing_sent();
}

#[laravel::test(app = common::create)]
async fn a_character_xml_forbids_is_refused(app: Application) {
    let http = common::fake_agent(common::created());
    let invoice = Invoice::new().comment("vezérlő\u{1}karakter");

    let error = common::generate_invoice(&app, &invoice)
        .await
        .expect_err("the document is refused");

    assert!(matches!(&error, Error::XmlNotValid { element } if element == "megjegyzes"));
    http.assert_nothing_sent();
}

#[test]
fn the_comparison_tells_documents_apart_by_order_and_text_only() {
    let reference = common::outline("<a><b>1 &amp; 2</b><c/></a>");

    assert_eq!(
        reference,
        common::outline("<a>\n  <b><![CDATA[1 & 2]]></b>\n  <c></c>\n</a>")
    );
    assert_ne!(reference, common::outline("<a><c/><b>1 &amp; 2</b></a>"));
    assert_ne!(reference, common::outline("<a><b>1 &amp; 3</b><c/></a>"));
    assert_ne!(
        reference,
        common::outline(r#"<a xmlns="urn:x"><b>1 &amp; 2</b><c/></a>"#)
    );
}
