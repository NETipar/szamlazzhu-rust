# Stored files

The client keeps two kinds of files on a [storage disk](https://laravel.com/rust/docs/filesystem) of your application: the PDFs of the documents, and, when you ask for it, the answers of the Számla Agent.

## The PDFs

The client stores the PDF of every document szamlazz.hu sends, as `szamlazzhu/pdf/<number>.pdf`. That covers a created or reversed invoice, a created or reversed receipt, and the PDF a query returns. The answer tells where the file went:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{Invoice, Szamlazzhu};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<Option<String>> {
    let created = szamlazzhu.generate_invoice(&Invoice::new()).await?;

    // Some("szamlazzhu/pdf/E-TESZT-2026-001.pdf")
    Ok(created.stored_pdf().map(str::to_owned))
}
```

The path is relative to the disk, so the disk's own functions read the file, serve it as a download, or give a temporary URL for it:

```rust
use laravel::storage::{self, FileResponse};

pub async fn download() -> laravel::Result<FileResponse> {
    Ok(storage::download("szamlazzhu/pdf/E-TESZT-2026-001.pdf")?.name("Invoice.pdf"))
}
```

There is no PDF to store when `SZAMLAZZHU_DOWNLOAD_PDF` is off, because szamlazz.hu sends none. To keep the PDFs in the answer without storing them, set `SZAMLAZZHU_SAVE_PDF` to `false`.

## The answers

With `SZAMLAZZHU_SAVE_RESPONSE_XML`, the client stores every answer of the Számla Agent, refusals included, to help you find out what szamlazz.hu answered. A file is named after what the answer is about, its form, and the time it arrived, in UTC:

```text
szamlazzhu/xml/response-invoice-text-2026-02-09_14-30-00.xml
szamlazzhu/xml/response-error-invoice-text-2026-02-09_14-31-12.xml
szamlazzhu/xml/response-receipt-xml-2026-02-09_14-32-40.xml
szamlazzhu/xml/response-taxpayer-xml-2026-02-09_14-33-05.xml
```

An XML answer is stored as it arrived. A text answer has no document of its own, so the client writes its headers and its body into one, with a PDF body as base64 text:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<response>
  <headers>
    <szlahu_szamlaszam>E-TESZT-2026-001</szlahu_szamlaszam>
    <content-type>application/pdf</content-type>
  </headers>
  <body>JVBERi0xLjQ=</body>
</response>
```

The session cookie is left out of the file. The file still holds everything else szamlazz.hu answered, the document included, so store the answers only where that data may be kept.

## The disk and the directories

The files go to the application's default disk, which `FILESYSTEM_DISK` names. `SZAMLAZZHU_STORAGE_DISK` names another disk. The directories are the `storage_pdf_path` and `storage_xml_path` settings, which your application sets in `with_config`:

```rust
use laravel::Application;
use netipar_szamlazzhu::{SzamlazzhuConfig, SzamlazzhuServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .with_config(|config, _| {
        let szamlazzhu = config.section_mut::<SzamlazzhuConfig>();

        szamlazzhu.storage_disk = Some("s3".to_owned());
        szamlazzhu.storage_pdf_path = "invoices".to_owned();
        szamlazzhu.storage_xml_path = "invoices/answers".to_owned();
    })
    .create();
# assert_eq!(
#     app.config().section::<SzamlazzhuConfig>().storage_disk.as_deref(),
#     Some("s3"),
# );
```

On a host whose local disk does not outlive a deployment, keep the files on an object storage disk.

## When a file cannot be stored

Storing a file never fails a request. By the time the client stores a PDF, the document exists at szamlazz.hu, and your application needs its number whatever happens to the file. So when the disk is missing or cannot be written:

- the request succeeds, and the answer holds the document's number and its PDF,
- `stored_pdf()` is `None`,
- the client logs the failure as an error, with the path of the file.

Check `stored_pdf()` where your application relies on the stored file:

```rust
use laravel::container::Inject;
use laravel::storage;
use netipar_szamlazzhu::{Invoice, Szamlazzhu};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let created = szamlazzhu.generate_invoice(&Invoice::new()).await?;
    let number = created.invoice_number().unwrap_or_default().to_owned();

    if let (None, Some(pdf)) = (created.stored_pdf(), created.pdf()) {
        // The package's disk failed: keep the PDF somewhere else.
        storage::disk("local")?
            .put(&format!("fallback/{number}.pdf"), pdf)
            .await?;
    }

    Ok(number)
}
```

## In your tests

The client stores the PDF of a [faked answer](testing.md) too. Fake the disk, and assert on the stored file:

```rust
use laravel::http::client;
use laravel::storage;
use laravel::testing::prelude::*;

# async fn example(app: Application) -> laravel::Result<()> {
let disk = storage::fake("local")?;

let _http = client::fake().with(
    "www.szamlazz.hu/*",
    client::response()
        .header("szlahu_szamlaszam", "E-TESZT-2026-001")
        .header("content-type", "application/pdf")
        .body("%PDF-1.4"),
);

app.post("/invoices").await.assert_ok();

disk.assert_contents("szamlazzhu/pdf/E-TESZT-2026-001.pdf", "%PDF-1.4")
    .await;
# Ok(()) }
```
