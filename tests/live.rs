//! A smoke test against the real szamlazz.hu. The tests are ignored by default: they need the
//! network and the Számla Agent key of a szamlazz.hu account.
//!
//! szamlazz.hu has no sandbox, so the tests only send requests that issue no document: a
//! taxpayer query, queries for the data and the PDF of an invoice that does not exist, and an
//! invoice preview, for which the published schema says that no document is created. Use the
//! key of a test account all the same. Give the key in the environment and name the ignored
//! tests:
//!
//! ```sh
//! SZAMLAZZHU_API_KEY=... cargo test --test live -- --ignored --nocapture --test-threads=1
//! ```
//!
//! `SZAMLAZZHU_LIVE_TAX_NUMBER` names the tax number of the taxpayer query; without it, the
//! query asks about the operator of szamlazz.hu.
//!
//! What the tests cover: szamlazz.hu accepts the requests as the package sends them, and
//! answers in the shape the package reads. What they leave uncovered: every request that
//! creates, reverses, pays, deletes or emails a document.

use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

use laravel::testing::prelude::*;
use laravel::time;
use netipar_szamlazzhu::{
    Buyer, Currency, Error, Invoice, InvoiceItem, InvoiceLookup, Language, PaymentMethod,
    Szamlazzhu, SzamlazzhuServiceProvider, VatRate,
};

/// The tax number the taxpayer query asks about, unless the environment names another.
const TAX_NUMBER: &str = "13421739";

/// An application that talks to szamlazz.hu with the Számla Agent key of the environment. It
/// stores no file.
fn create() -> Application {
    let key = env::var("SZAMLAZZHU_API_KEY").unwrap_or_default();

    assert!(
        !key.is_empty(),
        "set SZAMLAZZHU_API_KEY to run the live tests"
    );

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("SZAMLAZZHU_API_KEY", key)
        .with_env("SZAMLAZZHU_SAVE_PDF", "false")
        .with_providers(|providers| {
            providers.add(SzamlazzhuServiceProvider);
        })
        .create()
}

#[laravel::test(app = create)]
#[ignore = "calls the real szamlazz.hu, and needs SZAMLAZZHU_API_KEY"]
async fn a_taxpayer_query_is_answered(app: Application) {
    let tax_number = env::var("SZAMLAZZHU_LIVE_TAX_NUMBER").unwrap_or_else(|_| TAX_NUMBER.into());

    let taxpayer = app
        .resolve::<Szamlazzhu>()
        .await
        .taxpayer(&tax_number)
        .await
        .expect("szamlazz.hu answers the taxpayer query");

    println!(
        "{tax_number}: valid = {}, with data = {}",
        taxpayer.is_valid(),
        taxpayer.has_data()
    );
}

/// The number of an invoice no account holds.
fn unknown_invoice() -> InvoiceLookup {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after 1970")
        .as_nanos();

    InvoiceLookup::number(format!("NO-SUCH-{nanos}"))
}

/// Asserts that szamlazz.hu refused a query. An agent error shows that szamlazz.hu read the
/// request and that the package read the refusal; any other error is a request or an answer in
/// a shape one side does not expect.
#[track_caller]
fn assert_refused_by_the_agent(error: &Error) {
    println!("{error}");

    assert!(matches!(error, Error::Agent { .. }), "{error:?}");
}

#[laravel::test(app = create)]
#[ignore = "calls the real szamlazz.hu, and needs SZAMLAZZHU_API_KEY"]
async fn a_query_for_an_unknown_invoice_is_refused_by_the_agent(app: Application) {
    let answer = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_data(&unknown_invoice(), false)
        .await;

    match answer {
        Ok(data) => panic!(
            "there is no such invoice, yet the answer is:\n{}",
            data.xml()
        ),
        Err(error) => assert_refused_by_the_agent(&error),
    }
}

#[laravel::test(app = create)]
#[ignore = "calls the real szamlazz.hu, and needs SZAMLAZZHU_API_KEY"]
async fn a_query_for_the_pdf_of_an_unknown_invoice_is_refused_by_the_agent(app: Application) {
    let answer = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_pdf(&unknown_invoice())
        .await;

    match answer {
        Ok(invoice) => panic!("there is no such invoice, yet the answer is: {invoice:?}"),
        Err(error) => assert_refused_by_the_agent(&error),
    }
}

#[laravel::test(app = create)]
#[ignore = "calls the real szamlazz.hu, and needs SZAMLAZZHU_API_KEY"]
async fn an_invoice_preview_comes_back_as_a_pdf(app: Application) {
    let today = time::today();

    // A preview: szamlazz.hu renders the PDF, and issues no invoice. It has no seller, so the
    // details of the account apply.
    let invoice = Invoice::new()
        .preview_pdf(true)
        .issue_date(today)
        .fulfillment_date(today)
        .payment_due(today)
        .payment_method(PaymentMethod::BankTransfer)
        .currency(Currency::Huf)
        .language(Language::Hungarian)
        .comment("netipar-szamlazzhu live test")
        .buyer(
            Buyer::new()
                .name("Teszt Vevő")
                .zip_code("1234")
                .city("Budapest")
                .address("Teszt utca 1."),
        )
        .item(
            InvoiceItem::new()
                .name("Teszt tétel")
                .quantity(1)
                .quantity_unit("db")
                .net_unit_price(10000)
                .vat(VatRate::percent(27))
                .net_price(10000)
                .vat_amount(2700)
                .gross_amount(12700),
        );

    let preview = app
        .resolve::<Szamlazzhu>()
        .await
        .generate_invoice(&invoice)
        .await
        .expect("szamlazz.hu renders the preview");

    println!("{preview:?}");

    let pdf = preview.pdf().expect("the preview is a PDF");

    assert!(pdf.starts_with(b"%PDF"), "the preview is a PDF");
}
