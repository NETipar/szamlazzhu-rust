//! The PDFs and the answers the client stores on a storage disk.

mod common;

use laravel::foundation::ApplicationBuilder;
use laravel::http::client;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use netipar_szamlazzhu::{
    Invoice, InvoiceLookup, ReceiptLookup, Szamlazzhu, SzamlazzhuConfig, SzamlazzhuServiceProvider,
};

/// Where the PDF of the invoice of `common::created` is stored by default.
const PDF_PATH: &str = "szamlazzhu/pdf/E-TESZT-2026-001.pdf";

/// `common::PDF` as base64 text.
const PDF_BASE64: &str = "JVBERi0xLjQgZmFrZQ==";

/// The moment the tests about stored answers stop the clock at, and how it reads in a file name.
const MOMENT: &str = "2026-03-04T05:06:07Z";
const MOMENT_IN_NAME: &str = "2026-03-04_05-06-07";

/// The data of an invoice with its PDF, as the Számla Agent answers a data query.
const INVOICE_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<szamla xmlns="http://www.szamlazz.hu/szamla">
  <alap>
    <szamlaszam>E-TESZT-2026-001</szamlaszam>
  </alap>
  <pdf>JVBERi0xLjQgZmFrZQ==</pdf>
</szamla>"#;

/// The answer to a receipt request, shortened, with the receipt's PDF.
const RECEIPT_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<xmlnyugtavalasz xmlns="http://www.szamlazz.hu/xmlnyugtavalasz">
  <sikeres>true</sikeres>
  <nyugta>
    <alap>
      <nyugtaszam>NYGTA-2026-001</nyugtaszam>
    </alap>
  </nyugta>
  <nyugtaPdf>JVBERi0xLjQgZmFrZQ==</nyugtaPdf>
</xmlnyugtavalasz>"#;

/// The answer about a tax number without a valid taxpayer.
const TAXPAYER_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<QueryTaxpayerResponse>
  <result>
    <funcCode>OK</funcCode>
  </result>
  <taxpayerValidity>false</taxpayerValidity>
</QueryTaxpayerResponse>"#;

/// A host application with the package's own settings, which `common::configure` changes.
fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("SZAMLAZZHU_API_KEY", common::API_KEY)
        .with_providers(|providers| {
            providers.add(SzamlazzhuServiceProvider);
        })
}

fn create() -> Application {
    configure().create()
}

fn without_storing() -> Application {
    configure()
        .with_env("SZAMLAZZHU_SAVE_PDF", "false")
        .create()
}

fn without_pdf_downloads() -> Application {
    configure()
        .with_env("SZAMLAZZHU_DOWNLOAD_PDF", "false")
        .create()
}

fn on_another_disk() -> Application {
    configure()
        .with_env("SZAMLAZZHU_STORAGE_DISK", "public")
        .with_config(|config, _| {
            config.section_mut::<SzamlazzhuConfig>().storage_pdf_path = "invoices/".to_owned();
        })
        .create()
}

fn at_the_root_of_the_disk() -> Application {
    configure()
        .with_config(|config, _| {
            config
                .section_mut::<SzamlazzhuConfig>()
                .storage_pdf_path
                .clear();
        })
        .create()
}

fn on_a_missing_disk() -> Application {
    configure()
        .with_env("SZAMLAZZHU_STORAGE_DISK", "nowhere")
        .create()
}

fn storing_answers() -> Application {
    configure()
        .with_env("SZAMLAZZHU_SAVE_RESPONSE_XML", "true")
        .create()
}

fn storing_xml_answers() -> Application {
    configure()
        .with_env("SZAMLAZZHU_SAVE_RESPONSE_XML", "true")
        .with_env("SZAMLAZZHU_RESPONSE_TYPE", "2")
        .create()
}

/// Stops the application's clock at [`MOMENT`].
fn stop_the_clock(app: &Application) {
    app.travel_to(MOMENT.parse::<Timestamp>().expect("a timestamp"));
}

/// The path of a stored answer of the given kind.
fn answer_path(kind: &str) -> String {
    format!("szamlazzhu/xml/response-{kind}-{MOMENT_IN_NAME}.xml")
}

/// A stored file as text.
async fn stored(disk: &storage::FakeDisk, path: &str) -> String {
    let contents = disk.get(path).await.expect("the file is stored");

    String::from_utf8(contents.to_vec()).expect("the file is UTF-8")
}

/// The text of the element at the given path of local names, under the root element.
fn text_at(xml: &str, path: &[&str]) -> Option<String> {
    let document = roxmltree::Document::parse(xml).expect("well-formed XML");
    let mut element = document.root_element();

    for name in path {
        element = element
            .children()
            .find(|child| child.is_element() && child.tag_name().name() == *name)?;
    }

    Some(element.text().unwrap_or_default().to_owned())
}

#[laravel::test(app = create)]
async fn the_pdf_of_a_created_invoice_is_stored_by_default(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(common::created());

    let invoice = common::generate_invoice(&app, &Invoice::new()).await?;

    assert_eq!(invoice.stored_pdf(), Some(PDF_PATH));
    disk.assert_contents(PDF_PATH, common::PDF).await;

    Ok(())
}

#[laravel::test(app = without_storing)]
async fn the_settings_turn_the_storing_off(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(common::created());

    let invoice = common::generate_invoice(&app, &Invoice::new()).await?;

    assert_eq!(invoice.pdf(), Some(common::PDF));
    assert_eq!(invoice.stored_pdf(), None);
    disk.assert_missing(PDF_PATH).await;

    Ok(())
}

#[laravel::test(app = without_pdf_downloads)]
async fn an_answer_without_a_pdf_stores_no_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(common::created());

    let invoice = common::generate_invoice(&app, &Invoice::new()).await?;

    assert_eq!(invoice.stored_pdf(), None);
    disk.assert_missing(PDF_PATH).await;

    Ok(())
}

/// A preview is answered as szamlazz.hu answers one: with the totals and the PDF, and without
/// an invoice number.
#[laravel::test(app = create)]
async fn the_pdf_of_a_preview_has_no_number_to_be_stored_under(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(
        client::response()
            .header("szlahu_id", "0")
            .header("szlahu_nettovegosszeg", "10000")
            .header("szlahu_bruttovegosszeg", "12700")
            .header("content-type", "application/pdf")
            .body(common::PDF),
    );

    let preview = common::generate_invoice(&app, &Invoice::new().preview_pdf(true)).await?;

    assert_eq!(preview.invoice_number(), None);
    assert_eq!(preview.pdf(), Some(common::PDF));
    assert_eq!(preview.stored_pdf(), None);
    disk.assert_missing("szamlazzhu/pdf/.pdf").await;

    Ok(())
}

#[laravel::test(app = on_another_disk)]
async fn the_settings_name_the_disk_and_the_directory(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let public = storage::fake("public")?;
    let _http = common::fake_agent(common::created());

    let invoice = common::generate_invoice(&app, &Invoice::new()).await?;

    assert_eq!(invoice.stored_pdf(), Some("invoices/E-TESZT-2026-001.pdf"));
    public
        .assert_contents("invoices/E-TESZT-2026-001.pdf", common::PDF)
        .await;
    local.assert_missing(PDF_PATH).await;

    Ok(())
}

#[laravel::test(app = at_the_root_of_the_disk)]
async fn an_empty_directory_is_the_root_of_the_disk(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(common::created());

    let invoice = common::generate_invoice(&app, &Invoice::new()).await?;

    assert_eq!(invoice.stored_pdf(), Some("E-TESZT-2026-001.pdf"));
    disk.assert_contents("E-TESZT-2026-001.pdf", common::PDF)
        .await;

    Ok(())
}

#[laravel::test(app = create)]
async fn the_pdf_of_a_queried_invoice_is_stored(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(common::xml_answer(INVOICE_XML));

    let data = app
        .resolve::<Szamlazzhu>()
        .await
        .invoice_data(&InvoiceLookup::order_number("ORDER-1"), true)
        .await?;

    assert_eq!(data.invoice_number(), Some("E-TESZT-2026-001"));
    assert_eq!(data.stored_pdf(), Some(PDF_PATH));
    disk.assert_contents(PDF_PATH, common::PDF).await;

    Ok(())
}

#[laravel::test(app = create)]
async fn the_pdf_of_a_receipt_is_stored_under_its_number(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(
        client::response()
            .header("content-type", "application/xml")
            .body(RECEIPT_XML.to_owned()),
    );

    let receipt = app
        .resolve::<Szamlazzhu>()
        .await
        .receipt_data(&ReceiptLookup::number("NYGTA-2026-001"))
        .await?;

    assert_eq!(
        receipt.stored_pdf(),
        Some("szamlazzhu/pdf/NYGTA-2026-001.pdf")
    );
    disk.assert_contents("szamlazzhu/pdf/NYGTA-2026-001.pdf", common::PDF)
        .await;

    Ok(())
}

#[laravel::test(app = on_a_missing_disk)]
async fn a_pdf_that_cannot_be_stored_does_not_fail_the_request(app: Application) {
    let _http = common::fake_agent(common::created());

    let invoice = common::generate_invoice(&app, &Invoice::new())
        .await
        .expect("the invoice is created");

    assert_eq!(invoice.invoice_number(), Some("E-TESZT-2026-001"));
    assert_eq!(invoice.pdf(), Some(common::PDF));
    assert_eq!(invoice.stored_pdf(), None);
}

#[laravel::test(app = create)]
async fn an_answer_is_not_stored_by_default(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(common::created());
    stop_the_clock(&app);

    common::generate_invoice(&app, &Invoice::new()).await?;

    disk.assert_missing(&answer_path("invoice-text")).await;

    Ok(())
}

#[laravel::test(app = storing_answers)]
async fn a_text_answer_is_stored_as_a_document_of_its_headers_and_body(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(common::created().header(
        "set-cookie",
        "JSESSIONID=session-from-api; Path=/; Secure; HttpOnly",
    ));
    stop_the_clock(&app);

    common::generate_invoice(&app, &Invoice::new()).await?;

    let answer = stored(&disk, &answer_path("invoice-text")).await;

    assert_eq!(
        text_at(&answer, &["headers", "szlahu_szamlaszam"]).as_deref(),
        Some("E-TESZT-2026-001")
    );
    assert_eq!(
        text_at(&answer, &["headers", "content-type"]).as_deref(),
        Some("application/pdf")
    );
    assert_eq!(text_at(&answer, &["body"]).as_deref(), Some(PDF_BASE64));

    // The session id is a secret of the account, so it stays out of the file.
    assert_eq!(text_at(&answer, &["headers", "set-cookie"]), None);
    assert!(!answer.contains("session-from-api"));

    Ok(())
}

#[laravel::test(app = storing_answers)]
async fn a_refused_answer_is_stored_as_an_error(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(common::refused());
    stop_the_clock(&app);

    common::assert_refused(common::generate_invoice(&app, &Invoice::new()).await);

    let answer = stored(&disk, &answer_path("error-invoice-text")).await;

    assert_eq!(
        text_at(&answer, &["headers", "szlahu_error_code"]).as_deref(),
        Some("57")
    );
    assert_eq!(
        text_at(&answer, &["body"]).as_deref(),
        Some("xmlagentresponse=ERROR")
    );

    Ok(())
}

#[laravel::test(app = storing_answers)]
async fn an_xml_answer_is_stored_as_it_arrived(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(
        client::response()
            .header("content-type", "application/xml")
            .body(TAXPAYER_XML.to_owned()),
    );
    stop_the_clock(&app);

    app.resolve::<Szamlazzhu>()
        .await
        .taxpayer("12345678")
        .await?;

    disk.assert_contents(&answer_path("taxpayer-xml"), TAXPAYER_XML)
        .await;

    Ok(())
}

#[laravel::test(app = storing_xml_answers)]
async fn an_answer_that_should_be_xml_but_is_not_is_stored_with_its_headers(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = common::fake_agent(common::refused());
    stop_the_clock(&app);

    common::generate_invoice(&app, &Invoice::new())
        .await
        .expect_err("the answer is refused");

    let answer = stored(&disk, &answer_path("error-invoice-xml")).await;

    assert_eq!(
        text_at(&answer, &["headers", "szlahu_error_code"]).as_deref(),
        Some("57")
    );
    assert_eq!(
        text_at(&answer, &["body"]).as_deref(),
        Some("xmlagentresponse=ERROR")
    );

    Ok(())
}
