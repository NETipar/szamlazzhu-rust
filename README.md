# Szamlazz.hu for Laravel Rust

[Szamlazz.hu](https://www.szamlazz.hu) invoicing API integration for [Laravel Rust](https://github.com/laravel/rust) applications. It is the Rust port of [`netipar/szamlazzhu`](https://github.com/NETipar/szamlazzhu), the Laravel PHP package.

> [!NOTE]
> The crate covers the requests of the PHP package: invoices and the documents created like them, receipts, queries, and the taxpayer query. The requests that issue no document (a taxpayer query, invoice queries and an invoice preview) are checked against the real szamlazz.hu. The requests that create, reverse, pay, delete or email a document follow the PHP package request by request, and have not run against the real szamlazz.hu yet.

The guides are in English and in Hungarian: see [Documentation](#documentation). Magyar útmutatók: [docs/hu](docs/hu/).

## Installation

Requires Rust 1.99+ and `laravel-rust` 0.5. Add the crate to your application's `Cargo.toml`:

```toml
[dependencies]
netipar-szamlazzhu = "0.5"
```

An application on `laravel-rust` 0.2 requires `netipar-szamlazzhu = "0.2"` instead, and one on 0.1 requires `"0.1"`: two minor versions of the framework don't mix in one application. No version of the crate supports `laravel-rust` 0.3 or 0.4.

Then register the service provider in your application's `src/app.rs`:

```rust
use laravel::Application;
use netipar_szamlazzhu::SzamlazzhuServiceProvider;

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .create();
# assert_eq!(
#     app.config().section::<netipar_szamlazzhu::SzamlazzhuConfig>().api_url,
#     "https://www.szamlazz.hu/szamla/",
# );
```

## Configuration

The provider reads its settings from the environment:

- `SZAMLAZZHU_API_KEY`: the Számla Agent key of your szamlazz.hu account.
- `SZAMLAZZHU_API_URL`: the address of the Számla Agent endpoint. Defaults to `https://www.szamlazz.hu/szamla/`.
- `SZAMLAZZHU_DOWNLOAD_PDF`: whether szamlazz.hu sends the PDF of a document it creates. Defaults to `true`.
- `SZAMLAZZHU_RESPONSE_TYPE`: `1` for a text response, `2` for an XML response. Defaults to `1`.
- `SZAMLAZZHU_TIMEOUT`: how many seconds to wait for an answer. Defaults to `30`.
- `SZAMLAZZHU_CONNECT_TIMEOUT`: how many seconds to wait for the connection. Defaults to `0`, which keeps the HTTP client's own limit.
- `SZAMLAZZHU_AGGREGATOR`: the name of the aggregator the requests come through. Empty by default.
- `SZAMLAZZHU_SAVE_PDF`: whether the client [stores the PDF](#storing-the-pdfs-and-the-answers) of a document szamlazz.hu sends. Defaults to `true`.
- `SZAMLAZZHU_SAVE_RESPONSE_XML`: whether the client stores every answer of the Számla Agent. Defaults to `false`.
- `SZAMLAZZHU_STORAGE_DISK`: the [storage disk](https://laravel.com/rust/docs/filesystem) of the stored files. Defaults to the application's default disk.
- `SZAMLAZZHU_SESSION_DRIVER`: where the szamlazz.hu session id is kept between requests: `cache`, or `none` to keep no session. Defaults to `cache`.
- `SZAMLAZZHU_SESSION_CACHE_STORE`: the cache store that keeps the session id. Defaults to the application's default store.
- `SZAMLAZZHU_CERT_PATH`: a PEM file of the [certificate authorities](#a-certificate-file-of-your-own) the client trusts in place of the built-in ones. Unset by default.

The names are those of the PHP package, so its `.env` settings carry over, with these differences:

- The session lives in the application's [cache](https://laravel.com/rust/docs/cache), which has database and Redis stores of its own, so the PHP package's `file` and `database` session drivers are not there. Write the PHP package's `null` driver as `none`: the environment reads `null` as no value.
- Without `SZAMLAZZHU_STORAGE_DISK`, the files go to the application's default disk, which `FILESYSTEM_DISK` names, not always to `local`.
- `SZAMLAZZHU_LOG_CHANNEL` is not there: the client [logs](#logging) under a target of its own, which `LOG_LEVEL` filters.
- `SZAMLAZZHU_SAVE_REQUEST_XML` is not there. A request holds the API key, and the PHP package does not store it either.

Your application may override a setting in `with_config`, which runs after the provider has read the environment:

```rust
use laravel::Application;
use netipar_szamlazzhu::{SzamlazzhuConfig, SzamlazzhuServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .with_config(|config, _| {
        config.section_mut::<SzamlazzhuConfig>().api_url = "https://agent.example.test/szamla/".to_owned();
    })
    .create();
# assert_eq!(
#     app.config().section::<SzamlazzhuConfig>().api_url,
#     "https://agent.example.test/szamla/",
# );
```

## Usage

Inject the client into a handler, and create a document with it:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{Invoice, Szamlazzhu};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let invoice = Invoice::new();
    let created = szamlazzhu.generate_invoice(&invoice).await?;

    Ok(created.invoice_number().unwrap_or_default().to_owned())
}
```

`generate_invoice` returns an `InvoiceResponse` with the document's number, its identifier at szamlazz.hu, its totals, and its PDF as bytes when `SZAMLAZZHU_DOWNLOAD_PDF` is on. When szamlazz.hu created the invoice but could not email it to the buyer, `notification_failed()` tells so. The client also [stores the PDF](#storing-the-pdfs-and-the-answers) on a storage disk.

A request szamlazz.hu refuses fails with `Error::Agent`, which holds the Számla Agent's error code and message. The error messages are in Hungarian, as in the szamlazz.hu SDK:

```rust
use netipar_szamlazzhu::Error;

let error = Error::Agent {
    code: Some(57),
    message: "Hiányzó adat".to_owned(),
};

assert_eq!(error.to_string(), "Agent hiba: [57], Hiányzó adat");
```

### Building an invoice

Build a document with its fluent setters. Dates are `laravel::time::civil::Date` values and amounts are `laravel::numeric::Decimal` values, so a whole number converts by itself and a fraction parses from text:

```rust
use laravel::numeric::Decimal;
use laravel::time::civil::date;
use netipar_szamlazzhu::{
    Buyer, Currency, Invoice, InvoiceItem, Language, PaymentMethod, Seller, VatRate,
};

let invoice = Invoice::new()
    .issue_date(date(2026, 2, 9))
    .fulfillment_date(date(2026, 2, 9))
    .payment_due(date(2026, 2, 17))
    .payment_method(PaymentMethod::BankTransfer)
    .currency(Currency::Huf)
    .language(Language::Hungarian)
    .seller(
        Seller::new()
            .bank_name("OTP Bank")
            .bank_account_number("11111111-22222222-33333333"),
    )
    .buyer(
        Buyer::new()
            .name("Customer Kft.")
            .zip_code("1234")
            .city("Budapest")
            .address("Main Street 1.")
            .tax_number("12345678-1-42"),
    )
    .item(
        InvoiceItem::new()
            .name("Product name")
            .quantity(2)
            .quantity_unit("db")
            .net_unit_price("9999.5".parse::<Decimal>()?)
            .vat(VatRate::percent(27))
            .net_price(19999)
            .vat_amount("5399.73".parse::<Decimal>()?)
            .gross_amount("25398.73".parse::<Decimal>()?),
    );
# assert_eq!(invoice.kind(), netipar_szamlazzhu::InvoiceKind::Invoice);
# Ok::<_, laravel::Error>(())
```

The other documents szamlazz.hu creates like an invoice start from their own constructor: `Invoice::prepayment()`, `Invoice::final_invoice()`, `Invoice::corrective()`, `Invoice::proforma()` and `Invoice::delivery_note()`.

Pass any of them to `generate_invoice`.

### Reversing an invoice, recording payments, deleting a proforma invoice

A reverse invoice names the invoice it reverses, a payment names the invoice it is recorded on, and a proforma invoice is deleted by its number or by its order number:

```rust
use laravel::container::Inject;
use laravel::time::civil::date;
use netipar_szamlazzhu::{
    InvoiceCreditNote, InvoicePayment, PaymentMethod, ProformaLookup, ReverseInvoice, Szamlazzhu,
};

pub async fn settle(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let reversed = szamlazzhu
        .generate_reverse_invoice(&ReverseInvoice::new("E-TESZT-2026-001"))
        .await?;

    let payment = InvoicePayment::new("E-TESZT-2026-002").credit_note(
        InvoiceCreditNote::new(date(2026, 2, 10), 12700).payment_method(PaymentMethod::Cash),
    );

    szamlazzhu.pay_invoice(&payment).await?;

    szamlazzhu
        .delete_proforma(&ProformaLookup::number("D-TESZT-1"))
        .await?;

    Ok(reversed.invoice_number().unwrap_or_default().to_owned())
}
```

A payment request takes up to five credit notes. They are added to the payments szamlazz.hu already holds for the invoice; `additive(false)` makes them replace those.

### Querying an invoice

Look an invoice up by its number, by its order number, or by its external identifier. `invoice_data` returns the XML szamlazz.hu describes the invoice in, with the PDF when you ask for it, and `invoice_pdf` returns the PDF alone:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{InvoiceLookup, Szamlazzhu};

pub async fn show(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<(String, Vec<u8>)> {
    let invoice = InvoiceLookup::number("E-TESZT-2026-001");

    let data = szamlazzhu.invoice_data(&invoice, false).await?;
    let document = szamlazzhu.invoice_pdf(&invoice).await?;

    Ok((
        data.xml().to_owned(),
        document.pdf().unwrap_or_default().to_vec(),
    ))
}
```

### Receipts

A receipt is built like an invoice, from its own items and payments. The client creates it, reverses it, has szamlazz.hu email it, and asks for its data:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{
    Currency, PaymentMethod, Receipt, ReceiptCreditNote, ReceiptEmail, ReceiptItem,
    ReceiptLookup, ReverseReceipt, Szamlazzhu, VatRate,
};

pub async fn sell(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let receipt = Receipt::new()
        .prefix("NYGTA")
        .payment_method(PaymentMethod::Cash)
        .currency(Currency::Huf)
        .item(
            ReceiptItem::new()
                .name("Product name")
                .quantity(1)
                .quantity_unit("db")
                .net_unit_price(10000)
                .vat(VatRate::percent(27))
                .net_price(10000)
                .vat_amount(2700)
                .gross_amount(12700),
        )
        .credit_note(ReceiptCreditNote::new(12700));

    let created = szamlazzhu.generate_receipt(&receipt).await?;
    let number = created.receipt_number().unwrap_or_default().to_owned();

    szamlazzhu
        .send_receipt(&ReceiptEmail::new(&number).to("customer@example.com"))
        .await?;

    let stored = szamlazzhu
        .receipt_data(&ReceiptLookup::number(&number))
        .await?;

    if stored.is_reversed() {
        return Ok(number);
    }

    szamlazzhu
        .generate_reverse_receipt(&ReverseReceipt::new(&number))
        .await?;

    Ok(number)
}
```

Every receipt request returns a `ReceiptResponse`: the receipt's number, identifier, type, date, and its PDF when `SZAMLAZZHU_DOWNLOAD_PDF` is on. Its `xml()` is the whole answer, which also holds the items, the totals and the payments.

### Querying a taxpayer

`taxpayer` asks the tax authority's registry, through szamlazz.hu, about a tax number. Its first eight characters identify the taxpayer:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::Szamlazzhu;

pub async fn check(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<bool> {
    let taxpayer = szamlazzhu.taxpayer("12345678-1-42").await?;

    Ok(taxpayer.is_valid())
}
```

The `TaxpayerResponse` tells whether the taxpayer is valid; its `xml()` is the tax authority's answer, with the taxpayer's name and address.

### Storing the PDFs and the answers

The client stores the PDF of every document szamlazz.hu sends, as `szamlazzhu/pdf/<number>.pdf` on the storage disk, unless `SZAMLAZZHU_SAVE_PDF` is `false`. The answer tells where the file went:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{Invoice, Szamlazzhu};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<Option<String>> {
    let created = szamlazzhu.generate_invoice(&Invoice::new()).await?;

    // Some("szamlazzhu/pdf/E-TESZT-2026-001.pdf")
    Ok(created.stored_pdf().map(str::to_owned))
}
```

A PDF that cannot be stored does not fail the request, because the document exists at szamlazz.hu by then and you need its number. The client logs the failure as an error, `stored_pdf()` is `None`, and the PDF is still in `pdf()`.

With `SZAMLAZZHU_SAVE_RESPONSE_XML`, the client also stores every answer of the Számla Agent, refusals included, as `szamlazzhu/xml/response-<kind>-<time>.xml`. An XML answer is stored as it arrived; a text answer is stored as a document of its headers and its body. The session cookie is left out of the file.

The directories are the `storage_pdf_path` and `storage_xml_path` settings, which your application sets in `with_config`:

```rust
use laravel::Application;
use netipar_szamlazzhu::{SzamlazzhuConfig, SzamlazzhuServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .with_config(|config, _| {
        config.section_mut::<SzamlazzhuConfig>().storage_pdf_path = "invoices".to_owned();
    })
    .create();
# assert_eq!(
#     app.config().section::<SzamlazzhuConfig>().storage_xml_path,
#     "szamlazzhu/xml",
# );
```

### Attaching files to an invoice

szamlazz.hu sends the files attached to an invoice along with the invoice notification email. An invoice takes up to five of them, as the framework's HTTP client describes a file: one on disk, or one in memory.

```rust
use laravel::http::client::Attachment;
use netipar_szamlazzhu::Invoice;

let invoice = Invoice::new()
    .attachment(Attachment::from_path("storage/app/private/terms.pdf"))
    .attachment(Attachment::from_data("Thank you for your order.", "note.txt"));
# let _ = invoice;
```

A relative path is under the application's base path, and the file is read when the request is sent. To attach a file of a storage disk, read it and pass its contents to `Attachment::from_data`.

### Custom headers

`with_header` gives a copy of the client that sends a header of its own with every request, so the client your handlers share stays as it is:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{Invoice, Szamlazzhu};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<()> {
    szamlazzhu
        .with_header("X-Partner", "acme")
        .generate_invoice(&Invoice::new())
        .await?;

    Ok(())
}
```

To send a header with every request of your application, replace the package's client in `with_services`:

```rust
use laravel::Application;
use netipar_szamlazzhu::{Szamlazzhu, SzamlazzhuConfig, SzamlazzhuServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .with_services(|services| {
        services.singleton(async |app| {
            let config = app.config().section::<SzamlazzhuConfig>();

            Ok(Szamlazzhu::new(config).with_header("X-Partner", "acme"))
        });
    })
    .create();
# let _ = app;
```

### A certificate file of your own

`SZAMLAZZHU_CERT_PATH` names a PEM file of certificate authorities. The client then trusts only those when it connects to szamlazz.hu, in place of the built-in ones. When the file cannot be read, or it holds no certificate, every request fails with `Error::Certificate`.

### Logging

The client writes to your application's [log](https://laravel.com/rust/docs/logging) under the `netipar_szamlazzhu` target: each request and each stored file at `debug`, an invoice szamlazz.hu could not email to the buyer and a session id the cache could not read or keep at `warn`, and a file that could not be stored at `error`. The API key, the session id and the documents never reach the log. To see the `debug` lines, raise the target's level:

```ini
LOG_LEVEL=info,netipar_szamlazzhu=debug
```

### Faking szamlazz.hu in your tests

The requests go through Laravel's [HTTP client](https://laravel.com/rust/docs/http-client), so `client::fake()` answers them in your application's tests. A created invoice comes back with its number in the `szlahu_szamlaszam` header and its PDF as the body:

```rust
use laravel::http::client;
use laravel::testing::prelude::*;

# async fn example(app: Application) {
let http = client::fake().with(
    "www.szamlazz.hu/*",
    client::response()
        .header("szlahu_szamlaszam", "E-TESZT-2026-001")
        .header("content-type", "application/pdf")
        .body("%PDF-1.4"),
);

app.post("/invoices").await.assert_ok();

http.assert_sent(|request| {
    request.has_file("action-xmlagentxmlfile", "action-xmlagentxmlfile.xml")
});
# }
```

The client stores the PDF of the faked answer too. Call `storage::fake` on the disk first, or set `SZAMLAZZHU_SAVE_PDF` to `false` for your tests, to keep the files out of your application's storage.

## Documentation

| Topic | English | Magyar |
| --- | --- | --- |
| Configuration | [Configuration](docs/en/configuration.md) | [Konfiguráció](docs/hu/konfiguracio.md) |
| Invoices | [Invoices](docs/en/invoices.md) | [Számlák](docs/hu/szamlak.md) |
| Reverse, pay, delete, query | [The other invoice requests](docs/en/invoice-requests.md) | [További számlakérések](docs/hu/tovabbi-szamlakeresek.md) |
| Receipts | [Receipts](docs/en/receipts.md) | [Nyugták](docs/hu/nyugtak.md) |
| Taxpayer query | [Querying a taxpayer](docs/en/taxpayer.md) | [Adózó lekérdezése](docs/hu/adozo-lekerdezes.md) |
| Answers and errors | [Answers and errors](docs/en/answers-and-errors.md) | [Válaszok és hibák](docs/hu/valaszok-es-hibak.md) |
| Stored files | [Stored files](docs/en/stored-files.md) | [Mentett fájlok](docs/hu/mentett-fajlok.md) |
| Session, headers, certificate, logging | [The connection](docs/en/connection.md) | [A kapcsolat](docs/hu/kapcsolat.md) |
| Testing | [Testing](docs/en/testing.md) | [Tesztelés](docs/hu/teszteles.md) |
| Coming from the PHP package | [Coming from the PHP package](docs/en/coming-from-php.md) | [Áttérés a PHP-csomagról](docs/hu/atteres-a-php-csomagrol.md) |

## Testing

```sh
cargo test --locked --all-targets
cargo test --locked --doc
```

The examples in this README and in the guides under `docs/` run as doctests.

The tests fake szamlazz.hu. `tests/live.rs` holds the ones that call the real szamlazz.hu; they are ignored unless you name them and give a Számla Agent key. They only send requests that issue no document: a taxpayer query, queries for an invoice that does not exist, and an invoice preview. Use the key of a test account all the same:

```sh
SZAMLAZZHU_API_KEY=... cargo test --test live -- --ignored --test-threads=1
```

## Contributing

Please review the [contributing guide](.github/CONTRIBUTING.md) before opening a pull request.

## Security Vulnerabilities

Please review the [security policy](.github/SECURITY.md) on how to report security vulnerabilities.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).
