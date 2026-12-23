//! The request that records payments on an invoice, and what the client makes of its answer.
//! The fixture of a test's name holds the PHP package's request for the same payments.

mod common;

use laravel::http::client;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use netipar_szamlazzhu::{Error, InvoiceCreditNote, InvoicePayment, PaymentMethod, Szamlazzhu};

/// The form field the Számla Agent reads a payment request from.
const FIELD: &str = "action-szamla_agent_kifiz";

fn decimal(text: &str) -> Decimal {
    text.parse().expect("a decimal")
}

/// The answer to a recorded payment: text, with the invoice's number in the headers.
fn recorded() -> client::FakeResponse {
    client::response()
        .header("szlahu_szamlaszam", "E-TESZT-2026-001")
        .body("xmlagentresponse=DONE;E-TESZT-2026-001")
}

fn two_payments() -> InvoicePayment {
    InvoicePayment::new("E-TESZT-2026-001")
        .credit_note(InvoiceCreditNote::new(date(2026, 2, 10), 12700).description("Első részlet"))
        .credit_note(
            InvoiceCreditNote::new(date(2026, 2, 11), decimal("1500.5"))
                .payment_method(PaymentMethod::Cash),
        )
}

fn through_an_aggregator() -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_AGGREGATOR", "WooCommerce")
        .create()
}

fn xml_responses() -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_RESPONSE_TYPE", "2")
        .create()
}

#[laravel::test(app = common::create)]
async fn pay_invoice(app: Application) {
    let http = common::fake_agent(recorded());

    let paid = app
        .resolve::<Szamlazzhu>()
        .await
        .pay_invoice(&two_payments())
        .await
        .expect("the payments are recorded");

    common::assert_sent_as(&http, FIELD, "pay_invoice");
    assert_eq!(paid.invoice_number(), Some("E-TESZT-2026-001"));
    assert_eq!(paid.pdf(), None);
}

#[laravel::test(app = through_an_aggregator)]
async fn pay_invoice_not_additive(app: Application) {
    let http = common::fake_agent(recorded());

    let payment = InvoicePayment::new("E-TESZT-2026-001")
        .additive(false)
        .credit_note(InvoiceCreditNote::new(date(2026, 2, 10), 12700));

    app.resolve::<Szamlazzhu>()
        .await
        .pay_invoice(&payment)
        .await
        .expect("the payment is recorded");

    common::assert_sent_as(&http, FIELD, "pay_invoice_not_additive");
}

#[laravel::test(app = common::create)]
async fn pay_invoice_without_credit_notes(app: Application) {
    let http = common::fake_agent(recorded());

    app.resolve::<Szamlazzhu>()
        .await
        .pay_invoice(&InvoicePayment::new("E-TESZT-2026-001"))
        .await
        .expect("the request is accepted");

    common::assert_sent_as(&http, FIELD, "pay_invoice_without_credit_notes");
}

/// The PHP package formats the amount with `number_format()`, which rounds halves away from zero.
#[laravel::test(app = common::create)]
async fn half_a_cent_of_a_payment_rounds_away_from_zero(app: Application) {
    let http = common::fake_agent(recorded());

    let payment = InvoicePayment::new("E-TESZT-2026-001")
        .credit_note(InvoiceCreditNote::new(
            date(2026, 2, 10),
            decimal("100.125"),
        ))
        .credit_note(InvoiceCreditNote::new(
            date(2026, 2, 11),
            decimal("-100.125"),
        ));

    app.resolve::<Szamlazzhu>()
        .await
        .pay_invoice(&payment)
        .await
        .expect("the payments are recorded");

    let xml = common::sent_xml(&http, FIELD);

    assert!(xml.contains("<osszeg>100.13</osszeg>"), "{xml}");
    assert!(xml.contains("<osszeg>-100.13</osszeg>"), "{xml}");
}

#[laravel::test(app = xml_responses)]
async fn a_payment_is_asked_and_answered_as_text_whatever_the_settings(app: Application) {
    let http = common::fake_agent(recorded());

    app.resolve::<Szamlazzhu>()
        .await
        .pay_invoice(&two_payments())
        .await
        .expect("the text answer is read");

    common::assert_sent_as(&http, FIELD, "pay_invoice");
}

#[laravel::test(app = common::create)]
async fn more_credit_notes_than_the_agent_takes_are_refused(app: Application) {
    let http = common::fake_agent(recorded());

    let payment = (0..=InvoicePayment::CREDIT_NOTES_LIMIT)
        .fold(InvoicePayment::new("E-TESZT-2026-001"), |payment, _| {
            payment.credit_note(InvoiceCreditNote::new(date(2026, 2, 10), 100))
        });

    let error = app
        .resolve::<Szamlazzhu>()
        .await
        .pay_invoice(&payment)
        .await
        .expect_err("the request is refused");

    assert!(matches!(error, Error::TooManyCreditNotes));
    http.assert_nothing_sent();
}

#[laravel::test(app = common::create)]
async fn a_refused_payment_fails_with_the_agent_error(app: Application) {
    let _http = common::fake_agent(common::refused());

    let result = app
        .resolve::<Szamlazzhu>()
        .await
        .pay_invoice(&two_payments())
        .await;

    common::assert_refused(result);
}
