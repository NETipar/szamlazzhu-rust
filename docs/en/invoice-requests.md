# The other invoice requests

Besides creating a document, the client reverses an invoice, records payments on it, deletes a proforma invoice, and asks for the data and the PDF of an invoice.

## Reversing an invoice

A reverse (storno) invoice names the invoice it reverses. Its dates, its comment and its layout are optional:

```rust
use laravel::container::Inject;
use laravel::time::civil::date;
use netipar_szamlazzhu::{ReverseInvoice, Szamlazzhu};

pub async fn reverse(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let reverse = ReverseInvoice::new("E-TESZT-2026-001")
        .issue_date(date(2026, 2, 10))
        .fulfillment_date(date(2026, 2, 10))
        .comment("Cancelled order");

    let reversed = szamlazzhu.generate_reverse_invoice(&reverse).await?;

    Ok(reversed.invoice_number().unwrap_or_default().to_owned())
}
```

The answer is an `InvoiceResponse`, as for a created invoice: the number of the reverse invoice, its totals, and its PDF.

## Recording payments

A payment request names the invoice and holds up to five credit notes, each with its day, its amount, and how it was paid:

```rust
use laravel::container::Inject;
use laravel::time::civil::date;
use netipar_szamlazzhu::{InvoiceCreditNote, InvoicePayment, PaymentMethod, Szamlazzhu};

pub async fn pay(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<()> {
    let payment = InvoicePayment::new("E-TESZT-2026-001")
        .credit_note(
            InvoiceCreditNote::new(date(2026, 2, 10), 10000)
                .payment_method(PaymentMethod::Cash)
                .description("First instalment"),
        )
        .credit_note(InvoiceCreditNote::new(date(2026, 2, 20), 15400));

    szamlazzhu.pay_invoice(&payment).await?;

    Ok(())
}
```

A credit note is paid by bank transfer unless it says otherwise. The credit notes are added to the payments szamlazz.hu already holds for the invoice; `additive(false)` makes them replace those. A sixth credit note fails the request with `Error::TooManyCreditNotes` before anything is sent.

## Deleting a proforma invoice

A proforma invoice is deleted by its number, or by the number of the order it was issued for:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{ProformaLookup, Szamlazzhu};

pub async fn delete(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<()> {
    szamlazzhu
        .delete_proforma(&ProformaLookup::number("D-TESZT-2026-001"))
        .await?;

    szamlazzhu
        .delete_proforma(&ProformaLookup::order_number("ORDER-1"))
        .await?;

    Ok(())
}
```

## Asking for an invoice

Look an invoice up by its number, by the number of its order, or by its external identifier:

```rust
use netipar_szamlazzhu::InvoiceLookup;

let by_number = InvoiceLookup::number("E-TESZT-2026-001");
let by_order = InvoiceLookup::order_number("ORDER-1");
let by_external_id = InvoiceLookup::external_id("shop-42");
# assert_ne!(by_number, by_order);
# assert_ne!(by_order, by_external_id);
```

An empty external identifier fails the request with `Error::ExternalIdEmpty` before anything is sent.

### The data of an invoice

`invoice_data` returns the XML document szamlazz.hu describes the invoice in: its header, its seller and buyer, its items and its totals. Pass `true` to get the PDF along with it:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{InvoiceLookup, Szamlazzhu};

pub async fn show(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let data = szamlazzhu
        .invoice_data(&InvoiceLookup::order_number("ORDER-1"), true)
        .await?;

    let number = data.invoice_number().unwrap_or_default();
    let pdf_bytes = data.pdf().map_or(0, <[u8]>::len);

    Ok(format!("{number}: {pdf_bytes} bytes, {}", data.xml().len()))
}
```

The package does not read the document into types of its own: `xml()` is the answer as it arrived, for the XML reader your application uses.

### The PDF of an invoice

`invoice_pdf` returns the PDF alone, whatever `SZAMLAZZHU_DOWNLOAD_PDF` says:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{InvoiceLookup, Szamlazzhu};

pub async fn download(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<Vec<u8>> {
    let document = szamlazzhu
        .invoice_pdf(&InvoiceLookup::number("E-TESZT-2026-001"))
        .await?;

    Ok(document.pdf().unwrap_or_default().to_vec())
}
```

Both queries [store the PDF](stored-files.md) they receive, as a created invoice does.
