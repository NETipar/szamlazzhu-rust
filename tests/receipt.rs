//! The requests that create, reverse, email and query a receipt, and what the client makes of
//! their answers. The fixture of a test's name holds the PHP package's request for the same
//! document.

mod common;

use laravel::http::client;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use netipar_szamlazzhu::{
    Currency, Error, PaymentMethod, Receipt, ReceiptCreditNote, ReceiptEmail, ReceiptItem,
    ReceiptItemLedger, ReceiptLookup, ReverseReceipt, Szamlazzhu, VatRate,
};

/// The form fields the Számla Agent reads the receipt requests from.
const CREATE_FIELD: &str = "action-szamla_agent_nyugta_create";
const REVERSE_FIELD: &str = "action-szamla_agent_nyugta_storno";
const SEND_FIELD: &str = "action-szamla_agent_nyugta_send";
const GET_FIELD: &str = "action-szamla_agent_nyugta_get";

/// The answer to a receipt request, shortened: the receipt's details and its PDF, `common::PDF`
/// as base64 text.
const RECEIPT_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<xmlnyugtavalasz xmlns="http://www.szamlazz.hu/xmlnyugtavalasz">
  <sikeres>true</sikeres>
  <nyugta>
    <alap>
      <id>123456</id>
      <nyugtaszam>NYGTA-2026-001</nyugtaszam>
      <tipus>NY</tipus>
      <stornozott>false</stornozott>
      <kelt>2026-02-09</kelt>
      <fizmod>készpénz</fizmod>
      <penznem>HUF</penznem>
      <teszt>true</teszt>
    </alap>
    <osszegek>
      <totalossz>
        <brutto>12700</brutto>
      </totalossz>
    </osszegek>
  </nyugta>
  <nyugtaPdf>JVBERi0xLjQgZmFrZQ==</nyugtaPdf>
</xmlnyugtavalasz>"#;

/// The answer to a reverse receipt request, shortened.
const REVERSE_RECEIPT_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<xmlnyugtavalasz xmlns="http://www.szamlazz.hu/xmlnyugtavalasz">
  <sikeres>true</sikeres>
  <nyugta>
    <alap>
      <id>123457</id>
      <nyugtaszam>NYGTA-2026-002</nyugtaszam>
      <tipus>SN</tipus>
      <stornozott>false</stornozott>
      <stornozottNyugtaszam>NYGTA-2026-001</stornozottNyugtaszam>
      <kelt>2026-02-10</kelt>
    </alap>
  </nyugta>
</xmlnyugtavalasz>"#;

/// The answer to a refused receipt request: the error is in the document, not in the headers.
const REFUSED_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<xmlnyugtavalasz xmlns="http://www.szamlazz.hu/xmlnyugtavalasz">
  <sikeres>false</sikeres>
  <hibakod>338</hibakod>
  <hibauzenet>Ismételt hívásazonosító</hibauzenet>
</xmlnyugtavalasz>"#;

fn decimal(text: &str) -> Decimal {
    text.parse().expect("a decimal")
}

fn answer(xml: &str) -> client::FakeResponse {
    client::response()
        .header("content-type", "application/xml")
        .body(xml.to_owned())
}

fn without_pdf_downloads() -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_DOWNLOAD_PDF", "false")
        .create()
}

fn minimal_receipt() -> Receipt {
    Receipt::new()
        .prefix("NYGTA")
        .payment_method(PaymentMethod::Cash)
        .currency(Currency::Huf)
        .item(
            ReceiptItem::new()
                .name("Tanácsadás")
                .quantity(1)
                .quantity_unit("óra")
                .net_unit_price(10000)
                .vat(VatRate::percent(27))
                .net_price(10000)
                .vat_amount(2700)
                .gross_amount(12700),
        )
}

#[laravel::test(app = common::create)]
async fn receipt(app: Application) {
    let http = common::fake_agent(answer(RECEIPT_XML));

    let receipt = Receipt::new()
        .call_id("CALL-1")
        .prefix("NYGTA")
        .payment_method(PaymentMethod::Cash)
        .currency(Currency::Eur)
        .exchange_bank("MNB")
        .exchange_rate(decimal("385.5"))
        .comment("Nyugta megjegyzés")
        .pdf_template("A")
        .buyer_ledger_id("B-1")
        .order_number("ORDER-1")
        .item(
            ReceiptItem::new()
                .name("Termék")
                .id("SKU-1")
                .quantity(2)
                .quantity_unit("db")
                .net_unit_price(10000)
                .vat(VatRate::percent(27))
                .net_price(20000)
                .vat_amount(5400)
                .gross_amount(25400)
                .comment("Tétel megjegyzés")
                .ledger(
                    ReceiptItemLedger::new()
                        .revenue_ledger_number("911")
                        .vat_ledger_number("467"),
                )
                .data_deletion_code(3),
        )
        .item(
            ReceiptItem::new()
                .name("Szolgáltatás")
                .quantity(decimal("1.5"))
                .quantity_unit("óra")
                .net_unit_price(decimal("99.99"))
                .vat(VatRate::Aam)
                .net_price(decimal("149.99"))
                .vat_amount(0)
                .gross_amount(decimal("149.99")),
        )
        .credit_note(ReceiptCreditNote::new(20000).description("Készpénzben"))
        .credit_note(
            ReceiptCreditNote::new(decimal("5549.99")).payment_method(PaymentMethod::CreditCard),
        );

    let created = app
        .resolve::<Szamlazzhu>()
        .await
        .generate_receipt(&receipt)
        .await
        .expect("the receipt is created");

    common::assert_sent_as(&http, CREATE_FIELD, "receipt");

    assert_eq!(created.id(), Some(123_456));
    assert_eq!(created.receipt_number(), Some("NYGTA-2026-001"));
    assert_eq!(created.kind(), Some("NY"));
    assert!(!created.is_reversed());
    assert_eq!(created.reversed_receipt_number(), None);
    assert_eq!(created.created(), Some("2026-02-09"));
    assert_eq!(created.payment_method(), Some("készpénz"));
    assert_eq!(created.currency(), Some("HUF"));
    assert!(created.is_test());
    assert_eq!(created.pdf(), Some(common::PDF));
    assert_eq!(created.xml(), RECEIPT_XML);
}

#[laravel::test(app = common::create)]
async fn receipt_minimal(app: Application) {
    let http = common::fake_agent(answer(RECEIPT_XML));

    app.resolve::<Szamlazzhu>()
        .await
        .generate_receipt(&minimal_receipt())
        .await
        .expect("the receipt is created");

    common::assert_sent_as(&http, CREATE_FIELD, "receipt_minimal");
}

/// The PHP package formats the amount with `number_format()`, which rounds halves away from zero.
#[laravel::test(app = common::create)]
async fn half_a_cent_of_a_receipt_payment_rounds_away_from_zero(app: Application) {
    let http = common::fake_agent(answer(RECEIPT_XML));

    let receipt = minimal_receipt().credit_note(ReceiptCreditNote::new(decimal("100.125")));

    app.resolve::<Szamlazzhu>()
        .await
        .generate_receipt(&receipt)
        .await
        .expect("the receipt is created");

    let xml = common::sent_xml(&http, CREATE_FIELD);

    assert!(xml.contains("<osszeg>100.13</osszeg>"), "{xml}");
}

#[laravel::test(app = without_pdf_downloads)]
async fn receipt_without_pdf(app: Application) {
    let http = common::fake_agent(answer(RECEIPT_XML));

    let created = app
        .resolve::<Szamlazzhu>()
        .await
        .generate_receipt(&minimal_receipt())
        .await
        .expect("the receipt is created");

    common::assert_sent_as(&http, CREATE_FIELD, "receipt_without_pdf");
    assert_eq!(created.pdf(), None);
}

#[laravel::test(app = common::create)]
async fn reverse_receipt(app: Application) {
    let http = common::fake_agent(answer(REVERSE_RECEIPT_XML));

    let receipt = ReverseReceipt::new("NYGTA-2026-001")
        .pdf_template("A")
        .call_id("CALL-2");

    let reversed = app
        .resolve::<Szamlazzhu>()
        .await
        .generate_reverse_receipt(&receipt)
        .await
        .expect("the reverse receipt is created");

    common::assert_sent_as(&http, REVERSE_FIELD, "reverse_receipt");

    assert_eq!(reversed.receipt_number(), Some("NYGTA-2026-002"));
    assert_eq!(reversed.kind(), Some("SN"));
    assert_eq!(reversed.reversed_receipt_number(), Some("NYGTA-2026-001"));
    assert_eq!(reversed.pdf(), None);
}

#[laravel::test(app = common::create)]
async fn reverse_receipt_minimal(app: Application) {
    let http = common::fake_agent(answer(REVERSE_RECEIPT_XML));

    app.resolve::<Szamlazzhu>()
        .await
        .generate_reverse_receipt(&ReverseReceipt::new("NYGTA-2026-001"))
        .await
        .expect("the reverse receipt is created");

    common::assert_sent_as(&http, REVERSE_FIELD, "reverse_receipt_minimal");
}

#[laravel::test(app = common::create)]
async fn send_receipt(app: Application) {
    let http = common::fake_agent(answer(RECEIPT_XML));

    let email = ReceiptEmail::new("NYGTA-2026-001")
        .to("vevo@example.com")
        .reply_to("szamla@example.com")
        .subject("Nyugta értesítő")
        .content("Köszönjük a vásárlást!");

    app.resolve::<Szamlazzhu>()
        .await
        .send_receipt(&email)
        .await
        .expect("the receipt is sent");

    common::assert_sent_as(&http, SEND_FIELD, "send_receipt");
}

#[laravel::test(app = common::create)]
async fn send_receipt_minimal(app: Application) {
    let http = common::fake_agent(answer(RECEIPT_XML));

    // Empty details are left out, as unset ones are.
    let email = ReceiptEmail::new("NYGTA-2026-001").to("").subject("");

    app.resolve::<Szamlazzhu>()
        .await
        .send_receipt(&email)
        .await
        .expect("the receipt is sent");

    common::assert_sent_as(&http, SEND_FIELD, "send_receipt_minimal");
}

#[laravel::test(app = common::create)]
async fn receipt_data_by_number(app: Application) {
    let http = common::fake_agent(answer(RECEIPT_XML));

    let receipt = app
        .resolve::<Szamlazzhu>()
        .await
        .receipt_data(&ReceiptLookup::number("NYGTA-2026-001"))
        .await
        .expect("the data is returned");

    common::assert_sent_as(&http, GET_FIELD, "receipt_data_by_number");
    assert_eq!(receipt.receipt_number(), Some("NYGTA-2026-001"));
    assert_eq!(receipt.pdf(), Some(common::PDF));
}

#[laravel::test(app = common::create)]
async fn receipt_data_by_order_number(app: Application) {
    let http = common::fake_agent(answer(RECEIPT_XML));

    app.resolve::<Szamlazzhu>()
        .await
        .receipt_data(&ReceiptLookup::order_number("ORDER-1"))
        .await
        .expect("the data is returned");

    common::assert_sent_as(&http, GET_FIELD, "receipt_data_by_order_number");
}

#[laravel::test(app = without_pdf_downloads)]
async fn receipt_data_without_pdf(app: Application) {
    let http = common::fake_agent(answer(RECEIPT_XML));

    app.resolve::<Szamlazzhu>()
        .await
        .receipt_data(&ReceiptLookup::number("NYGTA-2026-001"))
        .await
        .expect("the data is returned");

    common::assert_sent_as(&http, GET_FIELD, "receipt_data_without_pdf");
}

#[laravel::test(app = common::create)]
async fn a_refused_receipt_fails_with_the_error_of_the_answer(app: Application) {
    let _http = common::fake_agent(answer(REFUSED_XML));

    let error = app
        .resolve::<Szamlazzhu>()
        .await
        .generate_receipt(&minimal_receipt())
        .await
        .expect_err("the request is refused");

    assert!(matches!(
        &error,
        Error::Agent {
            code: Some(338),
            ..
        }
    ));
    assert_eq!(
        error.to_string(),
        "Agent hiba: [338], Ismételt hívásazonosító"
    );
}

#[laravel::test(app = common::create)]
async fn an_unreadable_receipt_answer_is_refused(app: Application) {
    let _http = common::fake_agent(answer("<xmlnyugtavalasz><sikeres>true"));

    let error = app
        .resolve::<Szamlazzhu>()
        .await
        .receipt_data(&ReceiptLookup::number("NYGTA-2026-001"))
        .await
        .expect_err("the answer is refused");

    assert!(matches!(error, Error::ResponseXml(_)));
}

#[laravel::test(app = common::create)]
async fn more_credit_notes_than_the_agent_takes_are_refused(app: Application) {
    let http = common::fake_agent(answer(RECEIPT_XML));

    let receipt = (0..=Receipt::CREDIT_NOTES_LIMIT).fold(minimal_receipt(), |receipt, _| {
        receipt.credit_note(ReceiptCreditNote::new(100))
    });

    let error = app
        .resolve::<Szamlazzhu>()
        .await
        .generate_receipt(&receipt)
        .await
        .expect_err("the request is refused");

    assert!(matches!(error, Error::TooManyCreditNotes));
    http.assert_nothing_sent();
}
