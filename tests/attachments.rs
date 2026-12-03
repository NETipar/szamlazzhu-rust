//! The files attached to an invoice.

mod common;

use std::path::Path;

use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use netipar_szamlazzhu::{Error, Invoice};

/// The form field the Számla Agent reads an invoice from.
const FIELD: &str = "action-xmlagentxmlfile";

/// A file of the repository, by its path from the application's base path.
const TERMS: &str = "tests/fixtures/terms.txt";

#[laravel::test(app = common::create)]
async fn the_attachments_go_with_the_invoice_as_numbered_files(app: Application) {
    let http = common::fake_agent(common::created());

    let invoice = Invoice::new()
        .attachment(Attachment::from_data("In memory", "memory.txt"))
        .attachment(Attachment::from_path(TERMS));

    common::generate_invoice(&app, &invoice)
        .await
        .expect("the invoice is created");

    let request = common::sent_request(&http);
    let [document, first, second] = request.files() else {
        panic!("the request attaches the document and the two files");
    };

    assert_eq!(document.name(), FIELD);

    assert_eq!(first.name(), "attachfile1");
    assert_eq!(first.file_name(), "memory.txt");
    assert_eq!(first.contents(), b"In memory");

    let terms = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(TERMS))
        .expect("the fixture is there");

    assert_eq!(second.name(), "attachfile2");
    assert_eq!(second.file_name(), "terms.txt");
    assert_eq!(second.contents(), terms);
}

#[laravel::test(app = common::create)]
async fn an_invoice_without_attachments_sends_the_document_alone(app: Application) {
    let http = common::fake_agent(common::created());

    common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(common::sent_request(&http).files().len(), 1);
}

#[laravel::test(app = common::create)]
async fn more_attachments_than_the_agent_takes_are_refused(app: Application) {
    let http = common::fake_agent(common::created());

    let mut invoice = Invoice::new();

    for number in 0..=Invoice::ATTACHMENTS_LIMIT {
        invoice = invoice.attachment(Attachment::from_data("In memory", format!("{number}.txt")));
    }

    let error = common::generate_invoice(&app, &invoice)
        .await
        .expect_err("the invoice is refused");

    assert!(matches!(error, Error::TooManyAttachments));
    assert_eq!(
        error.to_string(),
        "Egy számlához legfeljebb 5 fájl csatolható"
    );
    assert!(http.sent().is_empty());
}

#[laravel::test(app = common::create)]
async fn an_attachment_that_cannot_be_read_fails_the_request(app: Application) {
    let _http = common::fake_agent(common::created());

    let invoice = Invoice::new().attachment(Attachment::from_path("tests/fixtures/missing.pdf"));

    let error = common::generate_invoice(&app, &invoice)
        .await
        .expect_err("the request is not sent");

    assert!(matches!(error, Error::Connection(_)));
    assert!(error.to_string().contains("missing.pdf"), "{error}");
}
