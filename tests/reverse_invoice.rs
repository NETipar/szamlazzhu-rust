//! The request that creates a reverse invoice, and what the client makes of its answer. The
//! fixture of a test's name holds the PHP package's request for the same document.

mod common;

use laravel::testing::prelude::*;
use laravel::time::civil::date;
use netipar_szamlazzhu::{InvoiceTemplate, ReverseInvoice, Szamlazzhu};

/// The form field the Számla Agent reads a reverse invoice request from.
const FIELD: &str = "action-szamla_agent_st";

fn reverse_invoice_document() -> ReverseInvoice {
    ReverseInvoice::new("E-TESZT-2026-001")
        .issue_date(date(2026, 2, 9))
        .fulfillment_date(date(2026, 2, 9))
        .comment("Sztornó megjegyzés")
        .template(InvoiceTemplate::Traditional)
}

/// An application whose settings ask for an XML answer without a PDF, through an aggregator.
fn xml_response_settings() -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_DOWNLOAD_PDF", "false")
        .with_env("SZAMLAZZHU_RESPONSE_TYPE", "2")
        .with_env("SZAMLAZZHU_AGGREGATOR", "WooCommerce")
        .create()
}

#[laravel::test(app = common::create)]
async fn reverse_invoice(app: Application) {
    let http = common::fake_agent(common::created());

    let reversed = app
        .resolve::<Szamlazzhu>()
        .await
        .generate_reverse_invoice(&reverse_invoice_document())
        .await
        .expect("the reverse invoice is created");

    common::assert_sent_as(&http, FIELD, "reverse_invoice");
    assert_eq!(reversed.invoice_number(), Some("E-TESZT-2026-001"));
    assert_eq!(reversed.pdf(), Some(common::PDF));
}

#[laravel::test(app = common::create)]
async fn reverse_invoice_minimal(app: Application) {
    let http = common::fake_agent(common::created());

    app.resolve::<Szamlazzhu>()
        .await
        .generate_reverse_invoice(&ReverseInvoice::new(""))
        .await
        .expect("the reverse invoice is created");

    common::assert_sent_as(&http, FIELD, "reverse_invoice_minimal");
}

#[laravel::test(app = xml_response_settings)]
async fn reverse_invoice_xml_response_settings(app: Application) {
    let http = common::fake_agent(common::xml_answer(
        "<xmlszamlavalasz><sikeres>true</sikeres></xmlszamlavalasz>",
    ));

    let reversed = app
        .resolve::<Szamlazzhu>()
        .await
        .generate_reverse_invoice(&reverse_invoice_document())
        .await
        .expect("the reverse invoice is created");

    common::assert_sent_as(&http, FIELD, "reverse_invoice_xml_response_settings");
    assert_eq!(reversed.pdf(), None);
}

#[laravel::test(app = common::create)]
async fn a_refused_reverse_invoice_fails_with_the_agent_error(app: Application) {
    let _http = common::fake_agent(common::refused());

    let result = app
        .resolve::<Szamlazzhu>()
        .await
        .generate_reverse_invoice(&reverse_invoice_document())
        .await;

    common::assert_refused(result);
}
