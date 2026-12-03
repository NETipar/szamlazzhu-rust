//! Shared by the test files: the host application, the fake answers of szamlazz.hu, and the
//! comparison of a sent request with the PHP package's fixture.

#![allow(dead_code, reason = "each test file uses its own part of the helpers")]

use std::path::Path;

use laravel::foundation::ApplicationBuilder;
use laravel::http::client::{self, FakeResponse, HttpFake, Request};
use laravel::testing::prelude::*;
use netipar_szamlazzhu::{Invoice, Szamlazzhu, SzamlazzhuServiceProvider};

/// The API key of the fixtures.
pub const API_KEY: &str = "test-api-key";

/// The bytes the fake answers send as the PDF of a document.
pub const PDF: &[u8] = b"%PDF-1.4 fake";

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("SZAMLAZZHU_API_KEY", API_KEY)
        .with_providers(|providers| {
            providers.add(SzamlazzhuServiceProvider);
        })
}

pub fn create() -> Application {
    configure().create()
}

/// The text answer to a created invoice: its details in the headers and its PDF as the body.
pub fn created() -> FakeResponse {
    client::response()
        .header("szlahu_szamlaszam", "E-TESZT-2026-001")
        .header("szlahu_id", "123456789")
        .header("szlahu_nettovegosszeg", "20000")
        .header("szlahu_bruttovegosszeg", "25400")
        .header("szlahu_kintlevoseg", "25400")
        .header(
            "szlahu_vevoifiokurl",
            "https%3A%2F%2Fwww.szamlazz.hu%2Fszamla%2F",
        )
        .header("content-type", "application/pdf")
        .body(PDF)
}

/// Answers every request to szamlazz.hu with `response`, and fails any other request.
pub fn fake_agent(response: impl Into<client::FakeHandler>) -> HttpFake {
    client::fake()
        .with("www.szamlazz.hu/*", response)
        .prevent_stray_requests()
}

/// The client as a handler receives it.
pub async fn generate_invoice(
    app: &Application,
    invoice: &Invoice,
) -> Result<netipar_szamlazzhu::InvoiceResponse, netipar_szamlazzhu::Error> {
    app.resolve::<Szamlazzhu>()
        .await
        .generate_invoice(invoice)
        .await
}

/// The only request the fake recorded.
#[track_caller]
pub fn sent_request(http: &HttpFake) -> Request {
    let mut requests = http.sent();

    assert_eq!(requests.len(), 1, "exactly one request is sent");

    requests.remove(0)
}

/// The request document of a sent request: the file of the form field the Számla Agent reads.
#[track_caller]
pub fn request_xml(request: &Request, field: &str) -> String {
    let [file] = request.files() else {
        panic!("the request attaches exactly one file");
    };

    assert_eq!(file.name(), field);
    assert_eq!(file.file_name(), format!("{field}.xml"));

    String::from_utf8(file.contents().to_vec()).expect("the request document is UTF-8")
}

/// The XML the PHP package sends in the scenario of the given name. The fixtures come from
/// `tests/fixtures/generate.php`.
#[track_caller]
pub fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/requests")
        .join(format!("{name}.xml"));

    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} cannot be read: {error}", path.display()))
}

/// Asserts that two documents hold the same elements with the same text, in the same order.
#[track_caller]
pub fn assert_same_xml(xml: &str, expected: &str) {
    assert_eq!(outline(xml), outline(expected), "the document was:\n{xml}");
}

/// The document as one line per element and attribute, in document order. Indentation and the
/// choice between CDATA and escaped text do not show in it.
pub fn outline(xml: &str) -> Vec<String> {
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
