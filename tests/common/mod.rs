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

/// The host application of the tests. It stores no PDF, so only the tests about storing, which
/// fake the disk, write files.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("SZAMLAZZHU_API_KEY", API_KEY)
        .with_env("SZAMLAZZHU_SAVE_PDF", "false")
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

/// The request document of the only request sent, read from the given form field.
#[track_caller]
pub fn sent_xml(http: &HttpFake, field: &str) -> String {
    request_xml(&sent_request(http), field)
}

/// Asserts that the only request sent carries, in the given form field, the request the PHP
/// package sends for the document of the given name.
#[track_caller]
pub fn assert_sent_as(http: &HttpFake, field: &str, name: &str) {
    assert_same_xml(&sent_xml(http, field), &fixture(name));
}

/// An XML answer with the given body, as the Számla Agent sends for a query.
pub fn xml_answer(body: &str) -> FakeResponse {
    client::response()
        .header("szlahu_szamlaszam", "E-TESZT-2026-001")
        .header("content-type", "application/xml")
        .body(body.to_owned())
}

/// The answer of a refused request: the error in the headers, with a text body.
pub fn refused() -> FakeResponse {
    client::response()
        .header("szlahu_error_code", "57")
        .header("szlahu_error", "Hi%C3%A1nyz%C3%B3+adat")
        .body("xmlagentresponse=ERROR")
}

/// The answer of a request the Számla Agent refuses in the body alone, as it does with a query:
/// an `xmlszamlavalasz` document, and no error header.
pub fn refused_in_body() -> FakeResponse {
    client::response()
        .header("content-type", "application/xml")
        .body(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<xmlszamlavalasz xmlns="http://www.szamlazz.hu/xmlszamlavalasz">
  <sikeres>false</sikeres>
  <hibakod>7</hibakod>
  <hibauzenet><![CDATA[Hiányzó adat: számla xml (ismeretlen számlaszám).]]></hibauzenet>
</xmlszamlavalasz>"#,
        )
}

/// Asserts that a request failed with the error of [`refused_in_body`].
#[track_caller]
pub fn assert_refused_in_body<T: std::fmt::Debug>(result: Result<T, netipar_szamlazzhu::Error>) {
    let error = result.expect_err("the request is refused");

    assert!(
        matches!(
            &error,
            netipar_szamlazzhu::Error::Agent { code: Some(7), .. }
        ),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        "Agent hiba: [7], Hiányzó adat: számla xml (ismeretlen számlaszám)."
    );
}

/// Asserts that a request failed with the error of [`refused`].
#[track_caller]
pub fn assert_refused<T: std::fmt::Debug>(result: Result<T, netipar_szamlazzhu::Error>) {
    let error = result.expect_err("the request is refused");

    assert_eq!(error.to_string(), "Agent hiba: [57], Hiányzó adat");
}

/// The XML the PHP package sends for the document of the given name.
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
