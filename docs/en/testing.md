# Testing

The client sends its requests through the framework's [HTTP client](https://laravel.com/rust/docs/http-client), so `client::fake()` answers them in your application's tests: no test talks to szamlazz.hu.

## Faking szamlazz.hu

Answer every request to szamlazz.hu with a fake response, and let any other outgoing request fail the test:

```rust
use laravel::http::client;
use laravel::testing::prelude::*;

# async fn example(app: Application) {
let http = client::fake()
    .with(
        "www.szamlazz.hu/*",
        client::response()
            .header("szlahu_szamlaszam", "E-TESZT-2026-001")
            .header("szlahu_nettovegosszeg", "20000")
            .header("szlahu_bruttovegosszeg", "25400")
            .header("content-type", "application/pdf")
            .body("%PDF-1.4"),
    )
    .prevent_stray_requests();

app.post("/invoices").await.assert_ok();

http.assert_sent(|request| {
    request.has_file("action-xmlagentxmlfile", "action-xmlagentxmlfile.xml")
});
# }
```

## The answers to fake

### A created invoice

szamlazz.hu answers an invoice request with the document's details in the `szlahu_*` response headers and its PDF as the body:

| Header | What the client reads from it |
| --- | --- |
| `szlahu_szamlaszam` | `invoice_number()` |
| `szlahu_id` | `invoice_id()` |
| `szlahu_nettovegosszeg`, `szlahu_bruttovegosszeg` | `net_total()`, `gross_total()` |
| `szlahu_kintlevoseg` | `receivables()` |
| `szlahu_vevoifiokurl` | `buyer_account_url()`, percent-encoded |
| `content-type: application/pdf` | The body is the PDF. |

An answer needs at least one `szlahu_*` header and a body, or the client refuses it.

### A refused request

A refusal carries the error in the headers. The message is percent-encoded, with `+` for a space:

```rust
use laravel::http::client;
use laravel::testing::prelude::*;

# async fn example(app: Application) {
let _http = client::fake().with(
    "www.szamlazz.hu/*",
    client::response()
        .header("szlahu_error_code", "57")
        .header("szlahu_error", "Hi%C3%A1nyz%C3%B3+adat")
        .body("xmlagentresponse=ERROR"),
);

// The client fails with `Error::Agent`: "Agent hiba: [57], Hiányzó adat".
app.post("/invoices").await.assert_server_error();
# }
```

Other failures have fakes of their own: the header `szlahu_down: true` is szamlazz.hu under maintenance, and `client::failed_connection()` is a request that never arrives.

### An invoice query

`invoice_data` is answered with the XML of the invoice, with its number in the `szlahu_szamlaszam` header and its PDF, when asked for, as base64 text in a `pdf` element:

```rust
use laravel::http::client;

let answer = client::response()
    .header("szlahu_szamlaszam", "E-TESZT-2026-001")
    .header("content-type", "application/xml")
    .body(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<szamla xmlns="http://www.szamlazz.hu/szamla">
  <alap>
    <szamlaszam>E-TESZT-2026-001</szamlaszam>
  </alap>
  <pdf>JVBERi0xLjQ=</pdf>
</szamla>"#,
    );
# let _ = answer;
```

A query that fails is answered with a document of another kind, which tells the error by itself, without the error headers. The client fails with `Error::Agent`, whose code is `7` here:

```rust
use laravel::http::client;

let refused = client::response()
    .header("content-type", "application/xml")
    .body(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<xmlszamlavalasz xmlns="http://www.szamlazz.hu/xmlszamlavalasz">
  <sikeres>false</sikeres>
  <hibakod>7</hibakod>
  <hibauzenet>Hiányzó adat: számla xml (ismeretlen számlaszám).</hibauzenet>
</xmlszamlavalasz>"#,
    );
# let _ = refused;
```

### A receipt

A receipt request is answered with an XML document that tells whether it succeeded:

```rust
use laravel::http::client;

let created = client::response()
    .header("content-type", "application/xml")
    .body(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<xmlnyugtavalasz xmlns="http://www.szamlazz.hu/xmlnyugtavalasz">
  <sikeres>true</sikeres>
  <nyugta>
    <alap>
      <id>123456</id>
      <nyugtaszam>NYGTA-2026-001</nyugtaszam>
      <tipus>NY</tipus>
      <stornozott>false</stornozott>
    </alap>
  </nyugta>
  <nyugtaPdf>JVBERi0xLjQ=</nyugtaPdf>
</xmlnyugtavalasz>"#,
    );

let refused = client::response()
    .header("content-type", "application/xml")
    .body(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<xmlnyugtavalasz xmlns="http://www.szamlazz.hu/xmlnyugtavalasz">
  <sikeres>false</sikeres>
  <hibakod>57</hibakod>
  <hibauzenet>Hiányzó adat</hibauzenet>
</xmlnyugtavalasz>"#,
    );
# let _ = (created, refused);
```

### A taxpayer

The taxpayer query is answered with the tax authority's document. The query succeeded when its `funcCode` is `OK`:

```rust
use laravel::http::client;

let answer = client::response()
    .header("content-type", "application/xml")
    .body(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<QueryTaxpayerResponse>
  <result>
    <funcCode>OK</funcCode>
  </result>
  <taxpayerValidity>true</taxpayerValidity>
</QueryTaxpayerResponse>"#,
    );
# let _ = answer;
```

## Asserting on what was sent

Every request posts its XML document as a file, in a form field of its own:

| Request | Form field |
| --- | --- |
| `generate_invoice` | `action-xmlagentxmlfile` |
| `generate_reverse_invoice` | `action-szamla_agent_st` |
| `pay_invoice` | `action-szamla_agent_kifiz` |
| `delete_proforma` | `action-szamla_agent_dijbekero_torlese` |
| `invoice_data` | `action-szamla_agent_xml` |
| `invoice_pdf` | `action-szamla_agent_pdf` |
| `generate_receipt` | `action-szamla_agent_nyugta_create` |
| `generate_reverse_receipt` | `action-szamla_agent_nyugta_storno` |
| `send_receipt` | `action-szamla_agent_nyugta_send` |
| `receipt_data` | `action-szamla_agent_nyugta_get` |
| `taxpayer` | `action-szamla_agent_taxpayer` |

The file's name is the field's name with `.xml`. The attachments of an invoice follow as `attachfile1` to `attachfile5`.

To check what a document holds, read the file of the request the fake recorded. The XML elements keep the Számla Agent's Hungarian names:

```rust
use laravel::http::client;
use laravel::testing::prelude::*;

# async fn example(app: Application) {
let http = client::fake().with(
    "www.szamlazz.hu/*",
    client::response()
        .header("szlahu_szamlaszam", "E-TESZT-2026-001")
        .body("%PDF-1.4"),
);

app.post("/invoices").await.assert_ok();

let requests = http.sent();
let document = String::from_utf8_lossy(requests[0].files()[0].contents());

assert!(document.contains("<nev>Customer Kft.</nev>"));
assert!(document.contains("<fizmod>átutalás</fizmod>"));
# }
```

## The stored PDFs

The client stores the PDF of a faked answer as it stores a real one. Fake the disk with `storage::fake` and assert on the file, as [Stored files](stored-files.md#in-your-tests) shows, or turn the storing off for every test in your application's `src/testing.rs`:

```rust
use laravel::Application;
use netipar_szamlazzhu::SzamlazzhuServiceProvider;

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_env("SZAMLAZZHU_SAVE_PDF", "false")
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .create();
# assert!(!app.config().section::<netipar_szamlazzhu::SzamlazzhuConfig>().save_pdf);
```

## The session

The session id lives in the application's cache, which is in memory in the tests. Two requests of one test share a session; two tests never do.
