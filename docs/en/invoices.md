# Invoices

`generate_invoice` creates an invoice at szamlazz.hu, and every other document szamlazz.hu creates like one: a prepayment, final or corrective invoice, a proforma invoice, and a delivery note.

## Creating an invoice

Inject the client into a handler, build the document, and send it:

```rust
use laravel::container::Inject;
use laravel::time::civil::date;
use netipar_szamlazzhu::{
    Buyer, Currency, Invoice, InvoiceItem, Language, PaymentMethod, Szamlazzhu, VatRate,
};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let invoice = Invoice::new()
        .issue_date(date(2026, 2, 9))
        .fulfillment_date(date(2026, 2, 9))
        .payment_due(date(2026, 2, 17))
        .payment_method(PaymentMethod::BankTransfer)
        .currency(Currency::Huf)
        .language(Language::Hungarian)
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
                .net_unit_price(10000)
                .vat(VatRate::percent(27))
                .net_price(20000)
                .vat_amount(5400)
                .gross_amount(25400),
        );

    let created = szamlazzhu.generate_invoice(&invoice).await?;

    Ok(created.invoice_number().unwrap_or_default().to_owned())
}
```

A document is a builder: every setter takes the document and gives it back, so the calls chain. A field you do not set is not sent.

The Számla Agent's schema requires the fulfillment date, the payment deadline, the payment method, the currency and the language of a document, the name, the postal code, the city and the address of the buyer, and the name, the quantity, the unit, the VAT rate and every amount of an item.

## The kinds of documents

Each kind starts from its own constructor, and takes the same fields as an invoice:

| Constructor | Document | What it needs besides an invoice's fields |
| --- | --- | --- |
| `Invoice::new()` | An invoice. | |
| `Invoice::prepayment()` | A prepayment invoice. | |
| `Invoice::final_invoice()` | A final invoice. | `prepayment_invoice_number`: the prepayment invoice it closes. |
| `Invoice::corrective()` | A corrective invoice. | `corrected_invoice_number`: the invoice it modifies. |
| `Invoice::proforma()` | A proforma invoice. | |
| `Invoice::delivery_note()` | A delivery note. | |

```rust
use netipar_szamlazzhu::{Invoice, InvoiceKind};

let final_invoice = Invoice::final_invoice().prepayment_invoice_number("E-TESZT-2026-001");
let corrective = Invoice::corrective().corrected_invoice_number("E-TESZT-2026-002");

assert_eq!(final_invoice.kind(), InvoiceKind::Final);
assert_eq!(corrective.kind(), InvoiceKind::Corrective);
```

An invoice that follows a proforma invoice names it with `proforma_number`. A reverse invoice is a request of its own: see [The other invoice requests](invoice-requests.md#reversing-an-invoice).

## The header fields

| Setter | What it sets |
| --- | --- |
| `issue_date`, `fulfillment_date`, `payment_due` | The dates of the document. |
| `payment_method` | How the document is paid: a `PaymentMethod`. |
| `currency` | The currency of the amounts: a `Currency`. |
| `language` | The language the document is issued in: a `Language`. |
| `comment` | A comment printed on the document. |
| `exchange_bank`, `exchange_rate` | The bank and the rate of a foreign currency. |
| `order_number` | The number of the order the document belongs to. You can look the document up by it later. |
| `proforma_number` | The proforma invoice the document follows. |
| `prepayment_invoice_number` | The prepayment invoice a final invoice closes. |
| `corrected_invoice_number` | The invoice a corrective invoice modifies. |
| `prefix` | The prefix of the document number. |
| `extra_logo` | The file name of an extra logo, uploaded to your szamlazz.hu account. |
| `correction_to_pay` | A correction of the amount to pay. |
| `paid` | Whether the document is already paid. |
| `eu_vat` | Whether the buyer is an EU taxpayer outside Hungary. |
| `template` | The layout of the invoice image: an `InvoiceTemplate`. |
| `preview_pdf` | Whether szamlazz.hu only renders a preview PDF instead of issuing the document. |
| `simple_items` | Whether the invoice image shows simplified items. |

A delivery note and a corrective invoice cannot have simplified items. The client refuses such a document with `Error::SimpleItemsNotAllowed` before it sends anything.

### Dates and amounts

A date is a `laravel::time::civil::Date`, and an amount is a `laravel::numeric::Decimal`, so no amount goes through a float. A whole number converts by itself, and a fraction parses from text:

```rust
use laravel::numeric::Decimal;
use laravel::time::civil::date;
use netipar_szamlazzhu::{Currency, Invoice, InvoiceItem};

let invoice = Invoice::new()
    .issue_date(date(2026, 2, 9))
    .currency(Currency::Eur)
    .exchange_bank("MNB")
    .exchange_rate("395.25".parse::<Decimal>()?)
    .item(
        InvoiceItem::new()
            .quantity(2)
            .net_unit_price("9.99".parse::<Decimal>()?),
    );
# let _ = invoice;
# Ok::<_, laravel::Error>(())
```

### The payment method

`PaymentMethod` names the methods szamlazz.hu knows. szamlazz.hu prints the text on the document as it is, so `PaymentMethod::Custom` carries any other method:

```rust
use netipar_szamlazzhu::PaymentMethod;

assert_eq!(PaymentMethod::BankTransfer.as_str(), "átutalás");
assert_eq!(PaymentMethod::CashOnDelivery.as_str(), "utánvét");
assert_eq!(PaymentMethod::Custom("Revolut".to_owned()).as_str(), "Revolut");
```

## The seller

Your account holds the seller's details, so a document needs no `Seller`. A `Seller` overrides some of them for one document: the bank and the account number, the signatory, and the notification email's reply-to address, subject and text.

```rust
use netipar_szamlazzhu::{Invoice, Seller};

let invoice = Invoice::new().seller(
    Seller::new()
        .bank_name("OTP Bank")
        .bank_account_number("11111111-22222222-33333333")
        .email_reply_to("billing@example.com")
        .email_subject("Your invoice")
        .email_content("Thank you for your order."),
);
# let _ = invoice;
```

## The buyer

szamlazz.hu needs at least the buyer's name and address. To have szamlazz.hu email the document to the buyer, give the address and turn the sending on:

```rust
use netipar_szamlazzhu::Buyer;

let buyer = Buyer::new()
    .name("Customer Kft.")
    .country("Magyarország")
    .zip_code("1234")
    .city("Budapest")
    .address("Main Street 1.")
    .tax_number("12345678-1-42")
    .email("customer@example.com")
    .send_email(true)
    .phone_number("+36201234567");
# let _ = buyer;
```

The other fields are the EU tax number (`tax_number_eu`), the group identification number (`group_id`), the Számla Agent's taxpayer code (`tax_payer`), a postal address of its own (`postal_name`, `postal_country`, `postal_zip_code`, `postal_city`, `postal_address`), the buyer's identifier in your records (`id`), the signatory (`signatory_name`), a comment, and the ledger details (`ledger`, a `BuyerLedger`).

## The items

szamlazz.hu does not calculate: send the net price, the VAT amount and the gross amount of every line, along with the quantity and the unit price.

```rust
use netipar_szamlazzhu::{InvoiceItem, InvoiceItemLedger, VatRate};

let item = InvoiceItem::new()
    .name("Consulting")
    .id("SKU-1")
    .quantity(3)
    .quantity_unit("hour")
    .net_unit_price(20000)
    .vat(VatRate::percent(27))
    .net_price(60000)
    .vat_amount(16200)
    .gross_amount(76200)
    .comment("January")
    .ledger(
        InvoiceItemLedger::new()
            .revenue_ledger_number("911")
            .vat_ledger_number("467"),
    );
# let _ = item;
```

`Invoice::item` adds one line, and `Invoice::items` adds any number of them.

### The VAT rate

A rate is a percentage, or one of the codes szamlazz.hu names for a line without a percentage:

```rust
use netipar_szamlazzhu::VatRate;

assert_eq!(VatRate::percent(27).to_string(), "27");
assert_eq!(VatRate::percent(5).to_string(), "5");
assert_eq!(VatRate::Aam.to_string(), "AAM");
assert_eq!(VatRate::Tam.to_string(), "TAM");
assert_eq!(VatRate::Eu.to_string(), "EU");
```

The codes are `Tam`, `Aam`, `Eu`, `Euk`, `Maa`, `FAfa`, `KAfa`, `Akk`, `Tahk`, `Eut`, `Eukt`, `Kbaet`, `Kbauk`, `Eam`, `Atk`, `Eufad37`, `Eufade`, `Eue` and `Ho`.

## A waybill

szamlazz.hu prints a waybill for the document when it has one. Each carrier has its own details:

```rust
use netipar_szamlazzhu::{Invoice, MplWaybill, Waybill};

let invoice = Invoice::new().waybill(
    Waybill::mpl(
        MplWaybill::new()
            .buyer_code("0000012345")
            .weight("2.5")
            .insured_value(25400),
    )
    .destination("Budapest")
    .barcode("PNTM0000012345"),
);
# let _ = invoice;
```

The carriers are MPL (`Waybill::mpl`), Pick Pack Pont (`Waybill::ppp`), Sprinter (`Waybill::sprinter`) and Transoflex (`Waybill::transoflex`).

## Attachments

szamlazz.hu sends the files attached to an invoice along with the invoice notification email. An invoice takes up to five of them, as the framework's HTTP client describes a file: one on disk, or one in memory.

```rust
use laravel::http::client::Attachment;
use netipar_szamlazzhu::Invoice;

let invoice = Invoice::new()
    .attachment(Attachment::from_path("storage/app/private/terms.pdf"))
    .attachment(Attachment::from_data("Thank you for your order.", "note.txt"));
# let _ = invoice;
```

A relative path is under the application's base path, and the file is read when the request is sent. To attach a file of a storage disk, read it and pass its contents to `Attachment::from_data`. A sixth attachment fails the request with `Error::TooManyAttachments`, and a file that cannot be read fails it with `Error::Connection`; nothing reaches szamlazz.hu in either case.

## The answer

`generate_invoice` returns an `InvoiceResponse`:

| Method | What it gives |
| --- | --- |
| `invoice_number()` | The number of the document. |
| `invoice_id()` | The identifier of the document at szamlazz.hu. |
| `net_total()`, `gross_total()` | The totals of the document. |
| `receivables()` | The amount the buyer still owes. |
| `buyer_account_url()` | The address where the buyer reaches the document in their szamlazz.hu account. |
| `pdf()` | The PDF as bytes, when `SZAMLAZZHU_DOWNLOAD_PDF` is on. |
| `stored_pdf()` | The path of the PDF on the storage disk, when the client [stored it](stored-files.md). |
| `notification_failed()` | Whether szamlazz.hu created the document but could not email it to the buyer. |

A request szamlazz.hu refuses fails with `Error::Agent`. See [Answers and errors](answers-and-errors.md).

## A preview

With `preview_pdf(true)`, szamlazz.hu renders the PDF of the document without issuing it. Use it to show a document before it is final:

```rust
use netipar_szamlazzhu::Invoice;

let preview = Invoice::new().preview_pdf(true);
# let _ = preview;
```

The answer to a preview holds the PDF and the totals, and no invoice number: `invoice_number()` is `None`. The client does not store the PDF of a preview, because a stored PDF is named after its number.
