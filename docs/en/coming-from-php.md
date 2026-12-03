# Coming from the PHP package

This package is the Rust port of [`netipar/szamlazzhu`](https://github.com/NETipar/szamlazzhu), the Laravel PHP package. It sends the same requests, and its settings keep their names. This guide lists what reads differently.

## The client

The PHP package's `Client` is `Szamlazzhu` here, which a handler receives as `Inject<Szamlazzhu>`. The requests keep their names in snake case, with these differences:

| PHP package | This package |
| --- | --- |
| `generateInvoice`, `generatePrePaymentInvoice`, `generateFinalInvoice`, `generateCorrectiveInvoice`, `generateProforma`, `generateDeliveryNote` | `generate_invoice`, with the document's kind set by its constructor |
| `generateReverseInvoice` | `generate_reverse_invoice` |
| `payInvoice` | `pay_invoice` |
| `deleteProforma` | `delete_proforma` |
| `getInvoiceData` | `invoice_data` |
| `getInvoicePdf` | `invoice_pdf` |
| `generateReceipt`, `generateReverseReceipt`, `sendReceipt` | `generate_receipt`, `generate_reverse_receipt`, `send_receipt` |
| `getReceiptData`, `getReceiptPdf` | `receipt_data`: the two send the same request |
| `getTaxPayer` | `taxpayer` |
| `addCustomHeader` | `with_header`, which gives a copy of the client |

## The documents

- **One invoice type.** `Invoice` stands for the PHP package's `Invoice`, `PrePaymentInvoice`, `FinalInvoice`, `CorrectiveInvoice`, `Proforma` and `DeliveryNote`. A constructor sets the kind: `Invoice::new()`, `Invoice::prepayment()`, `Invoice::final_invoice()`, `Invoice::corrective()`, `Invoice::proforma()`, `Invoice::delivery_note()`.
- **No header object.** The fields of `getHeader()` are on the document itself: `$invoice->getHeader()->setPaymentMethod(...)` is `invoice.payment_method(...)`.
- **Builders.** A document's fields are private. A setter takes the document and gives it back, named after the field without `set`: `setIssueDate` is `issue_date`, `addItem` is `item`.
- **A request has its own type.** A reverse invoice is a `ReverseInvoice` that names the invoice, a payment is an `InvoicePayment` with its `InvoiceCreditNote`s, an emailed receipt is a `ReceiptEmail`, and a query takes an `InvoiceLookup`, a `ProformaLookup` or a `ReceiptLookup` in place of a text and a `LookupType`.
- **Dates and amounts.** A date is a `laravel::time::civil::Date`, not text, and an amount is a `laravel::numeric::Decimal`, not a float.
- **The VAT rate.** `VatRate::percent(27)` takes any percentage; the codes are variants such as `VatRate::Aam`.
- **Attachments.** `addAttachment($path)` is `attachment(Attachment::from_path(path))`, with the framework's `Attachment`, which also holds a file in memory.

```rust
use laravel::time::civil::date;
use netipar_szamlazzhu::{Invoice, InvoiceItem, PaymentMethod, VatRate};

let invoice = Invoice::proforma()
    .issue_date(date(2026, 2, 9))
    .payment_method(PaymentMethod::BankTransfer)
    .item(InvoiceItem::new().name("Product name").vat(VatRate::percent(27)));
# assert_eq!(invoice.kind(), netipar_szamlazzhu::InvoiceKind::Proforma);
```

The APIs the PHP package's README lists as deprecated are not ported.

## The answers

The PHP package answers every request with an `ApiResponse`. Here a request returns a `Result`, and each kind of answer has its own type:

| PHP package | This package |
| --- | --- |
| `isSuccess()`, `isFailed()` | The `Result`: `Ok` or `Err`. |
| `getErrorCode()`, `getErrorMsg()`, the exceptions | The `Error`, such as `Error::Agent { code, message }`. |
| `getDocumentNumber()` | `invoice_number()` or `receipt_number()` |
| `getPdfFile()`, `toPdf()` | `pdf()` |
| `toXml()` | `xml()` on the answers that are XML documents |
| `toArray()`, `toJson()` | Not there: read `xml()` with the XML reader of your application. |

The data of an invoice, the items of a receipt and the data of a taxpayer are not read into arrays or types: `xml()` gives the answer as it arrived.

## The errors

The PHP package's exception classes are the variants of one `Error` enum. Their messages are the same Hungarian messages.

| PHP package | This package |
| --- | --- |
| `ConnectionException` | `Error::Connection` |
| `ResponseException` | `Error::Agent`, `Error::TaxpayerQuery`, `Error::SystemDown`, `Error::EmptyResponse`, `Error::InvalidResponse`, `Error::ResponseXml` |
| `ValidationException` | `Error::SimpleItemsNotAllowed`, `Error::ExternalIdEmpty` |
| `InvalidArgumentException` of `addAttachment` | `Error::TooManyAttachments`, when the request is sent |
| `XmlBuildException` | `Error::XmlNotValid` |

Three cases fail here that pass in the PHP package:

- More than five credit notes fail with `Error::TooManyCreditNotes`: the PHP package keeps the first five and drops the rest.
- An attachment that cannot be read when the request is sent fails with `Error::Connection`: the PHP package leaves it out and logs a warning.
- A certificate file that cannot be read fails with `Error::Certificate`: the PHP package ignores it.

## Settings

The `SZAMLAZZHU_*` variables keep their names and their defaults, with these differences:

| Setting | Difference |
| --- | --- |
| `SZAMLAZZHU_SESSION_DRIVER` | `cache`, or `none`. The `file` and `database` drivers are not there: the framework's cache has database and Redis stores of its own. Write `null` as `none`, because the environment reads `null` as no value. |
| `SZAMLAZZHU_SESSION_DISK`, `SZAMLAZZHU_SESSION_TABLE` | Not there, and neither is the migration. |
| `SZAMLAZZHU_STORAGE_DISK` | Without it, the files go to the application's default disk, not always to `local`. |
| `SZAMLAZZHU_SAVE_REQUEST_XML` | Not there. A request holds the API key, and the PHP package does not store it either. |
| `SZAMLAZZHU_LOG_CHANNEL` | Not there. The client logs under the `netipar_szamlazzhu` target, which `LOG_LEVEL` filters. |
| `storage.pdf_path`, `storage.xml_path`, `session.cache_prefix`, `session.ttl` | The `storage_pdf_path`, `storage_xml_path`, `session_cache_prefix` and `session_ttl` fields of `SzamlazzhuConfig`, set in `with_config`. |

There is no configuration file to publish, and no facade: see [Configuration](configuration.md).

## Stored files

- A stored answer leaves out the session cookie, and an XML answer is stored as it arrived, without the response headers the PHP package adds to it.
- A file that cannot be stored does not fail the request, and the answer's `stored_pdf()` tells whether the PDF was stored.

## What the two packages share

The request documents are the same: the tests of this package compare every request with the XML the PHP package sends for the same document.
