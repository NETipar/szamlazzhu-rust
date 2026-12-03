//! The certificate authorities the client trusts in place of the built-in ones.

mod common;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

use laravel::testing::prelude::*;
use netipar_szamlazzhu::{Error, Invoice};

/// A file of the repository's fixtures.
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn with_certificate(path: &Path) -> Application {
    common::configure()
        .with_env("SZAMLAZZHU_CERT_PATH", path.to_str().expect("a UTF-8 path"))
        .create()
}

fn with_a_missing_file() -> Application {
    with_certificate(&fixture("missing.pem"))
}

/// A file that is there, but holds no certificate.
fn with_a_file_without_certificates() -> Application {
    with_certificate(&fixture("terms.txt"))
}

/// Answers one request on a local port as the Számla Agent answers a created invoice, over
/// plain HTTP. Returns the address of the endpoint.
fn local_agent() -> (String, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("the bound address");

    let agent = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("a connection");
        let mut reader = BufReader::new(stream);
        let mut body_length = 0;

        // The request must be read to its end before the answer, or the client sees a reset.
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).expect("a header line");

            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                body_length = value.trim().parse().expect("a body length");
            }

            if line.trim_end().is_empty() {
                break;
            }
        }

        let mut body = vec![0; body_length];
        reader.read_exact(&mut body).expect("the request body");

        let mut answer = b"HTTP/1.1 200 OK\r\n\
            szlahu_szamlaszam: E-TESZT-2026-001\r\n\
            content-type: application/pdf\r\n\
            connection: close\r\n"
            .to_vec();

        answer.extend(format!("content-length: {}\r\n\r\n", common::PDF.len()).as_bytes());
        answer.extend(common::PDF);

        reader
            .into_inner()
            .write_all(&answer)
            .expect("the answer is written");
    });

    (format!("http://{address}/szamla/"), agent)
}

#[laravel::test(app = with_a_missing_file)]
async fn a_missing_certificate_file_fails_every_request(app: Application) {
    let http = common::fake_agent(common::created());

    for _ in 0..2 {
        let error = common::generate_invoice(&app, &Invoice::new())
            .await
            .expect_err("the request is not sent");

        assert!(
            matches!(&error, Error::Certificate { path, .. } if *path == fixture("missing.pem"))
        );
        assert!(
            error
                .to_string()
                .starts_with("A megadott certifikációs fájl nem használható"),
            "{error}"
        );
    }

    assert!(http.sent().is_empty());
}

#[laravel::test(app = with_a_file_without_certificates)]
async fn a_file_without_a_certificate_fails_every_request(app: Application) {
    let http = common::fake_agent(common::created());

    let error = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect_err("the request is not sent");

    assert!(matches!(error, Error::Certificate { .. }));
    assert!(
        error.to_string().ends_with("the file holds no certificate"),
        "{error}"
    );
    assert!(http.sent().is_empty());
}

/// The test sends a real request, so that the client builds its transport with the file's
/// authorities. The endpoint speaks plain HTTP: whom the transport trusts is not tested here.
#[laravel::test]
async fn the_client_sends_its_requests_with_the_authorities_of_the_file() {
    let (endpoint, agent) = local_agent();

    let app = common::configure()
        .with_env("SZAMLAZZHU_API_URL", &endpoint)
        .with_env(
            "SZAMLAZZHU_CERT_PATH",
            fixture("authority.pem").to_str().expect("a UTF-8 path"),
        )
        .create();

    let invoice = app
        .scope(async || common::generate_invoice(&app, &Invoice::new()).await)
        .await
        .expect("the invoice is created");

    assert_eq!(invoice.invoice_number(), Some("E-TESZT-2026-001"));
    assert_eq!(invoice.pdf(), Some(common::PDF));

    agent.join().expect("the local agent answered");
}
