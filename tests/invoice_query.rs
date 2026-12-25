//! The requests that ask for an invoice's data and PDF, and what the client makes of their
//! answers. The fixture of a test's name holds the PHP package's request for the same query.

mod common;

use laravel::testing::prelude::*;
use netipar_szamlazzhu::{Error, InvoiceLookup, Szamlazzhu};

/// The form field the Számla Agent reads an invoice data query from.
const DATA_FIELD: &str = "action-szamla_agent_xml";

/// The form field the Számla Agent reads an invoice PDF query from.
const PDF_FIELD: &str = "action-szamla_agent_pdf";

/// The data of an invoice, shortened, as the Számla Agent answers a data query.
const INVOICE_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<szamla xmlns="http://www.szamlazz.hu/szamla">
  <alap>
    <szamlaszam>E-TESZT-2026-001</szamlaszam>
  </alap>
</szamla>"#;

/// The same data with the invoice's PDF: `common::PDF` as base64 text.
const INVOICE_XML_WITH_PDF: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<szamla xmlns="http://www.szamlazz.hu/szamla">
  <alap>
    <szamlaszam>E-TESZT-2026-001</szamlaszam>
  </alap>
  <pdf>JVBERi0xLjQgZmFrZQ==</pdf>
</szamla>"#;

fn xml_responses() -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_RESPONSE_TYPE", "2")
        .create()
}

fn without_pdf_downloads() -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_DOWNLOAD_PDF", "false")
        .create()
}

/// Asserts that a data query for the invoice is sent as the fixture of the given name.
async fn assert_data_asked_as(
    app: &Application,
    invoice: &InvoiceLookup,
    with_pdf: bool,
    name: &str,
) {
    let http = common::fake_agent(common::xml_answer(INVOICE_XML));

    app.resolve::<Szamlazzhu>()
        .await
        .invoice_data(invoice, with_pdf)
        .await
        .expect("the data is returned");

    common::assert_sent_as(&http, DATA_FIELD, name);
}

/// Asserts that a PDF query for the invoice is sent as the fixture of the given name.
async fn assert_pdf_asked_as(app: &Application, invoice: &InvoiceLookup, name: &str) {
    let http = common::fake_agent(common::created());

    app.resolve::<Szamlazzhu>()
        .await
        .invoice_pdf(invoice)
        .await
        .expect("the PDF is returned");

    common::assert_sent_as(&http, PDF_FIELD, name);
}

#[laravel::test(app = common::create)]
async fn invoice_data_by_number(app: Application) {
    let invoice = InvoiceLookup::number("E-TESZT-2026-001");

    assert_data_asked_as(&app, &invoice, false, "invoice_data_by_number").await;
}

#[laravel::test(app = common::create)]
async fn invoice_data_by_order_number(app: Application) {
    let invoice = InvoiceLookup::order_number("ORDER-1");

    assert_data_asked_as(&app, &invoice, false, "invoice_data_by_order_number").await;
}

#[laravel::test(app = common::create)]
async fn invoice_data_by_external_id(app: Application) {
    let invoice = InvoiceLookup::external_id("EXT-1");

    assert_data_asked_as(&app, &invoice, false, "invoice_data_by_external_id").await;
}

#[laravel::test(app = common::create)]
async fn invoice_data_with_pdf(app: Application) {
    let invoice = InvoiceLookup::number("E-TESZT-2026-001");

    assert_data_asked_as(&app, &invoice, true, "invoice_data_with_pdf").await;
}

#[laravel::test(app = common::create)]
async fn invoice_pdf_by_number(app: Application) {
    let invoice = InvoiceLookup::number("E-TESZT-2026-001");

    assert_pdf_asked_as(&app, &invoice, "invoice_pdf_by_number").await;
}

#[laravel::test(app = common::create)]
async fn invoice_pdf_by_order_number(app: Application) {
    let invoice = InvoiceLookup::order_number("ORDER-1");

    assert_pdf_asked_as(&app, &invoice, "invoice_pdf_by_order_number").await;
}

#[laravel::test(app = common::create)]
async fn invoice_pdf_by_external_id(app: Application) {
    let invoice = InvoiceLookup::external_id("EXT-1");

    assert_pdf_asked_as(&app, &invoice, "invoice_pdf_by_external_id").await;
}

#[laravel::test(app = xml_responses)]
async fn invoice_pdf_xml_response(app: Application) {
    let http = common::fake_agent(common::xml_answer(INVOICE_XML_WITH_PDF));

    let invoice = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_pdf(&InvoiceLookup::number("E-TESZT-2026-001"))
        .await
        .expect("the PDF is returned");

    common::assert_sent_as(&http, PDF_FIELD, "invoice_pdf_xml_response");
    assert_eq!(invoice.pdf(), Some(common::PDF));
}

#[laravel::test(app = common::create)]
async fn the_data_is_the_xml_of_the_answer(app: Application) {
    let _http = common::fake_agent(common::xml_answer(INVOICE_XML));

    let data = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_data(&InvoiceLookup::number("E-TESZT-2026-001"), false)
        .await
        .expect("the data is returned");

    assert_eq!(data.xml(), INVOICE_XML);
    assert_eq!(data.pdf(), None);
}

#[laravel::test(app = common::create)]
async fn the_pdf_comes_with_the_data_when_it_is_asked_for(app: Application) {
    let _http = common::fake_agent(common::xml_answer(INVOICE_XML_WITH_PDF));

    let data = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_data(&InvoiceLookup::number("E-TESZT-2026-001"), true)
        .await
        .expect("the data is returned");

    assert_eq!(data.pdf(), Some(common::PDF));
}

#[laravel::test(app = without_pdf_downloads)]
async fn the_pdf_query_returns_the_pdf_even_when_downloads_are_off(app: Application) {
    let _http = common::fake_agent(common::created());

    let invoice = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_pdf(&InvoiceLookup::number("E-TESZT-2026-001"))
        .await
        .expect("the PDF is returned");

    assert_eq!(invoice.pdf(), Some(common::PDF));
}

#[laravel::test(app = common::create)]
async fn an_empty_external_id_is_refused(app: Application) {
    let http = common::fake_agent(common::created());
    let szamlazzhu = app.resolve::<Szamlazzhu>().await;
    let invoice = InvoiceLookup::external_id("  ");

    let data = szamlazzhu.invoice_data(&invoice, false).await;
    let pdf = szamlazzhu.invoice_pdf(&invoice).await;

    assert!(matches!(data, Err(Error::ExternalIdEmpty)));
    assert!(matches!(pdf, Err(Error::ExternalIdEmpty)));
    assert_eq!(
        Error::ExternalIdEmpty.to_string(),
        "A külső számlaazonosító üres"
    );
    http.assert_nothing_sent();
}

#[laravel::test(app = common::create)]
async fn an_unreadable_data_answer_is_refused(app: Application) {
    let _http = common::fake_agent(common::xml_answer("<szamla><alap>"));

    let error = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_data(&InvoiceLookup::number("E-TESZT-2026-001"), false)
        .await
        .expect_err("the answer is refused");

    assert!(matches!(error, Error::ResponseXml(_)));
}

#[laravel::test(app = common::create)]
async fn a_refused_query_fails_with_the_agent_error(app: Application) {
    let _http = common::fake_agent(common::refused());

    let result = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_pdf(&InvoiceLookup::number("E-TESZT-2026-001"))
        .await;

    common::assert_refused(result);
}

#[laravel::test(app = common::create)]
async fn a_data_query_refused_in_the_body_fails_with_the_agent_error(app: Application) {
    let _http = common::fake_agent(common::refused_in_body());

    let result = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_data(&InvoiceLookup::number("NO-SUCH-INVOICE"), false)
        .await;

    common::assert_refused_in_body(result);
}

#[laravel::test(app = common::create)]
async fn a_pdf_query_refused_in_the_body_fails_with_the_agent_error(app: Application) {
    let _http = common::fake_agent(common::refused_in_body());

    let result = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_pdf(&InvoiceLookup::number("NO-SUCH-INVOICE"))
        .await;

    common::assert_refused_in_body(result);
}

#[laravel::test(app = common::create)]
async fn the_number_of_a_queried_invoice_comes_from_its_data_without_the_header(app: Application) {
    let _http = common::fake_agent(
        laravel::http::client::response()
            .header("content-type", "application/xml")
            .body(INVOICE_XML.to_owned()),
    );

    let data = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_data(&InvoiceLookup::order_number("ORDER-1"), false)
        .await
        .expect("the data is returned");

    assert_eq!(data.invoice_number(), Some("E-TESZT-2026-001"));
}

#[laravel::test(app = common::create)]
async fn the_page_of_another_server_is_not_the_data_of_an_invoice(app: Application) {
    let _http = common::fake_agent(common::foreign_page());

    let result = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_data(&InvoiceLookup::number("E-TESZT-2026-001"), false)
        .await;

    common::assert_invalid_response(result);
}

#[laravel::test(app = xml_responses)]
async fn the_page_of_another_server_is_not_the_pdf_of_an_invoice(app: Application) {
    let _http = common::fake_agent(common::foreign_page());

    let result = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_pdf(&InvoiceLookup::number("E-TESZT-2026-001"))
        .await;

    common::assert_invalid_response(result);
}
