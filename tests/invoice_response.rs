//! What the client makes of the Számla Agent's answer to an invoice request.

mod common;

use laravel::http::client;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use netipar_szamlazzhu::{Error, Invoice};

fn decimal(text: &str) -> Decimal {
    text.parse().expect("a decimal")
}

fn without_pdf() -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_DOWNLOAD_PDF", "false")
        .create()
}

fn xml_response() -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_RESPONSE_TYPE", "2")
        .create()
}

#[laravel::test(app = common::create)]
async fn a_text_response_gives_the_number_the_totals_and_the_pdf(app: Application) {
    let _http = common::fake_agent(common::created());

    let invoice = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(invoice.invoice_number(), Some("E-TESZT-2026-001"));
    assert_eq!(invoice.invoice_id(), Some(123_456_789));
    assert_eq!(invoice.net_total(), Some(&decimal("20000")));
    assert_eq!(invoice.gross_total(), Some(&decimal("25400")));
    assert_eq!(invoice.receivables(), Some(&decimal("25400")));
    assert_eq!(
        invoice.buyer_account_url(),
        Some("https://www.szamlazz.hu/szamla/")
    );
    assert_eq!(invoice.pdf(), Some(common::PDF));
    assert!(!invoice.notification_failed());
}

#[laravel::test(app = without_pdf)]
async fn the_pdf_is_left_out_when_the_download_is_off(app: Application) {
    let _http = common::fake_agent(common::created());

    let invoice = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(invoice.invoice_number(), Some("E-TESZT-2026-001"));
    assert_eq!(invoice.pdf(), None);
}

#[laravel::test(app = common::create)]
async fn a_text_body_that_is_not_a_pdf_is_not_taken_for_one(app: Application) {
    let _http = common::fake_agent(
        client::response()
            .header("szlahu_szamlaszam", "E-TESZT-2026-001")
            .header("content-type", "text/plain")
            .body("xmlagentresponse=DONE;E-TESZT-2026-001"),
    );

    let invoice = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(invoice.pdf(), None);
}

#[laravel::test(app = xml_response)]
async fn an_xml_response_holds_the_pdf_as_base64_text(app: Application) {
    let _http = common::fake_agent(
        client::response()
            .header("szlahu_szamlaszam", "E-TESZT-2026-001")
            .header("szlahu_bruttovegosszeg", "25400")
            .body(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<xmlszamlavalasz xmlns="http://www.szamlazz.hu/xmlszamlavalasz">
  <sikeres>true</sikeres>
  <szamlaszam>E-TESZT-2026-001</szamlaszam>
  <pdf>JVBERi0x
LjQgZmFrZQ==</pdf>
</xmlszamlavalasz>"#,
            ),
    );

    let invoice = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(invoice.invoice_number(), Some("E-TESZT-2026-001"));
    assert_eq!(invoice.gross_total(), Some(&decimal("25400")));
    assert_eq!(invoice.pdf(), Some(common::PDF));
}

#[laravel::test(app = xml_response)]
async fn an_unreadable_xml_response_is_refused(app: Application) {
    let _http = common::fake_agent(
        client::response()
            .header("szlahu_szamlaszam", "E-TESZT-2026-001")
            .body("<xmlszamlavalasz><sikeres>true"),
    );

    let error = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect_err("the answer is refused");

    assert!(matches!(error, Error::ResponseXml(_)));
    assert!(
        error
            .to_string()
            .starts_with("A válasz XML feldolgozása sikertelen")
    );
}

#[laravel::test(app = common::create)]
async fn an_agent_error_carries_its_code_and_message(app: Application) {
    let _http = common::fake_agent(
        client::response()
            .header("szlahu_error_code", "57")
            .header("szlahu_error", "Hi%C3%A1nyz%C3%B3+adat%3A+vev%C5%91")
            .body("xmlagentresponse=ERROR"),
    );

    let error = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect_err("the request is refused");

    assert!(matches!(
        &error,
        Error::Agent { code: Some(57), message } if message == "Hiányzó adat: vevő"
    ));
    assert_eq!(error.to_string(), "Agent hiba: [57], Hiányzó adat: vevő");
}

#[laravel::test(app = common::create)]
async fn a_failed_notification_does_not_fail_the_created_invoice(app: Application) {
    let _http = common::fake_agent(
        common::created()
            .header("szlahu_error_code", "56")
            .header("szlahu_error", "Az+%C3%A9rtes%C3%ADt%C5%91+nem+ment+ki"),
    );

    let invoice = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(invoice.invoice_number(), Some("E-TESZT-2026-001"));
    assert!(invoice.notification_failed());
}

#[laravel::test(app = common::create)]
async fn maintenance_is_reported(app: Application) {
    let _http = common::fake_agent(common::created().header("szlahu_down", "true"));

    let error = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect_err("the answer is refused");

    assert!(matches!(error, Error::SystemDown));
}

#[laravel::test(app = common::create)]
async fn an_answer_without_a_body_is_refused(app: Application) {
    let _http =
        common::fake_agent(client::response().header("szlahu_szamlaszam", "E-TESZT-2026-001"));

    let error = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect_err("the answer is refused");

    assert!(matches!(error, Error::EmptyResponse));
    assert_eq!(
        error.to_string(),
        "A Számla Agent válaszában nincs tartalom!"
    );
}

#[laravel::test(app = common::create)]
async fn an_answer_without_the_agent_headers_is_refused(app: Application) {
    let _http = common::fake_agent(client::response().body("<html>Bad Gateway</html>"));

    let error = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect_err("the answer is refused");

    assert!(matches!(error, Error::InvalidResponse));
    assert_eq!(error.to_string(), "Érvénytelen válasz!");
}

#[laravel::test(app = common::create)]
async fn a_failed_connection_is_reported(app: Application) {
    let _http = common::fake_agent(client::failed_connection());

    let error = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect_err("the request fails");

    assert!(matches!(error, Error::Connection(_)));
    assert!(error.to_string().starts_with("Sikertelen kapcsolódás - "));
}

#[laravel::test(app = xml_response)]
async fn an_xml_response_refused_in_the_body_fails_with_the_agent_error(app: Application) {
    let _http = common::fake_agent(common::refused_in_body());

    common::assert_refused_in_body(common::generate_invoice(&app, &Invoice::new()).await);
}

#[laravel::test(app = xml_response)]
async fn the_error_headers_tell_the_refusal_when_the_body_is_not_xml(app: Application) {
    let _http = common::fake_agent(common::refused());

    common::assert_refused(common::generate_invoice(&app, &Invoice::new()).await);
}

#[laravel::test(app = xml_response)]
async fn a_refusal_without_a_reason_still_fails(app: Application) {
    let _http = common::fake_agent(
        client::response().body("<xmlszamlavalasz><sikeres>false</sikeres></xmlszamlavalasz>"),
    );

    let error = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect_err("the request is refused");

    assert!(matches!(&error, Error::Agent { code: None, .. }));
    assert_eq!(
        error.to_string(),
        "Agent hiba: [], A Számla Agent elutasította a kérést"
    );
}

#[laravel::test(app = xml_response)]
async fn a_failed_notification_in_an_xml_body_does_not_fail_the_created_invoice(app: Application) {
    let _http = common::fake_agent(client::response().body(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<xmlszamlavalasz xmlns="http://www.szamlazz.hu/xmlszamlavalasz">
  <sikeres>false</sikeres>
  <hibakod>56</hibakod>
  <hibauzenet>Az értesítő nem ment ki</hibauzenet>
  <szamlaszam>E-TESZT-2026-001</szamlaszam>
</xmlszamlavalasz>"#,
    ));

    let invoice = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(invoice.invoice_number(), Some("E-TESZT-2026-001"));
    assert!(invoice.notification_failed());
}

#[laravel::test(app = xml_response)]
async fn the_page_of_another_server_is_not_an_xml_response(app: Application) {
    let _http = common::fake_agent(common::foreign_page());

    common::assert_invalid_response(common::generate_invoice(&app, &Invoice::new()).await);
}
