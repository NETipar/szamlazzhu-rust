# Answers and errors

Every request of the client returns a `Result`: the answer of szamlazz.hu read into a type, or an `Error` that tells what stopped the request.

## The answers

| Request | Answer |
| --- | --- |
| `generate_invoice`, `generate_reverse_invoice`, `pay_invoice`, `invoice_pdf` | [`InvoiceResponse`](invoices.md#the-answer) |
| `invoice_data` | [`InvoiceData`](invoice-requests.md#the-data-of-an-invoice) |
| `delete_proforma` | nothing: the request succeeded or it failed |
| `generate_receipt`, `generate_reverse_receipt`, `send_receipt`, `receipt_data` | [`ReceiptResponse`](receipts.md#the-answer) |
| `taxpayer` | [`TaxpayerResponse`](taxpayer.md#the-answer) |

The `Debug` output of an invoice or a receipt answer shows the size of its PDF and of its XML, not their contents.

### An invoice szamlazz.hu could not email

When szamlazz.hu creates an invoice but cannot email it to the buyer, the request does not fail: the invoice exists. `notification_failed()` tells that it happened, and the client logs a warning.

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{Invoice, Szamlazzhu};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let created = szamlazzhu.generate_invoice(&Invoice::new()).await?;

    if created.notification_failed() {
        // Send the invoice to the buyer some other way.
    }

    Ok(created.invoice_number().unwrap_or_default().to_owned())
}
```

## The errors

`Error` is one enum. Its messages are in Hungarian, as in the szamlazz.hu SDK.

### Before anything is sent

| Error | When | Message |
| --- | --- | --- |
| `SimpleItemsNotAllowed` | A delivery note or a corrective invoice asks for simplified items. | `Egyszerűsített számlaképet szállítólevél és helyesbítő számla esetén nem lehet használni` |
| `XmlNotValid` | A value holds a character XML cannot carry, such as a control character. `element` names the XML element. | `Az összeállított XML nem érvényes: …` |
| `ExternalIdEmpty` | A query by external identifier has an empty identifier. | `A külső számlaazonosító üres` |
| `TooManyCreditNotes` | A payment request or a receipt holds more than five credit notes. | `Egy kérésben legfeljebb 5 jóváírás rögzíthető` |
| `TooManyAttachments` | An invoice holds more than five attachments. | `Egy számlához legfeljebb 5 fájl csatolható` |
| `Certificate` | The [certificate file](connection.md#a-certificate-file-of-your-own) of the settings cannot be used. | `A megadott certifikációs fájl nem használható …` |

### On the way

| Error | When | Message |
| --- | --- | --- |
| `Connection` | The request did not reach szamlazz.hu, no answer arrived in time, or the request could not be sent as it is. It holds the HTTP client's error. | `Sikertelen kapcsolódás - …` |

### In the answer

| Error | When | Message |
| --- | --- | --- |
| `Agent` | The Számla Agent refused the request. It holds the agent's error code and message. | `Agent hiba: [57], …` |
| `TaxpayerQuery` | The taxpayer query was refused. Its code is a word. | `Agent hiba: [INVALID_REQUEST], …` |
| `SystemDown` | szamlazz.hu is under maintenance. | `Az oldal jelenleg karbantartás alatt áll. Kérjük, látogass vissza pár perc múlva.` |
| `EmptyResponse` | The answer has no body. | `A Számla Agent válaszában nincs tartalom!` |
| `InvalidResponse` | The answer does not come from the Számla Agent, such as the error page of a proxy. | `Érvénytelen válasz!` |
| `ResponseXml` | The XML of the answer cannot be read. | `A válasz XML feldolgozása sikertelen: …` |

The Számla Agent tells a refusal in the `szlahu_error` response headers, or in an XML body alone, as it does when a query fails. The client reads both into `Error::Agent`.

## Handling an error

`Error` is not exhaustive, so a `match` on it needs an arm for the errors a later version adds:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{Error, Invoice, Szamlazzhu};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    match szamlazzhu.generate_invoice(&Invoice::new()).await {
        Ok(created) => Ok(created.invoice_number().unwrap_or_default().to_owned()),

        // szamlazz.hu refused the document: tell the user why.
        Err(Error::Agent { code, message }) => Ok(format!("Refused ({code:?}): {message}")),

        // Nothing is wrong with the document: try again later.
        Err(Error::SystemDown) => Ok("szamlazz.hu is under maintenance".to_owned()),

        Err(error) => Err(error.into()),
    }
}
```

An error converts into `laravel::Error`, so a handler returns it with `?`.

### The agent's error code

`Error::Agent` holds the Számla Agent's code when it sent a numeric one, and its message as szamlazz.hu wrote it:

```rust
use netipar_szamlazzhu::Error;

let error = Error::Agent {
    code: Some(57),
    message: "Hiányzó adat".to_owned(),
};

assert_eq!(error.to_string(), "Agent hiba: [57], Hiányzó adat");
```

### A request that may have arrived

An `Error::Connection` does not tell whether szamlazz.hu received the request. When the answer did not arrive in time, szamlazz.hu may have created the document all the same, and sending the request again would create a second one.

Give every invoice the `order_number` of your own order, and ask for the invoice by it before you send the request again:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{Error, Invoice, InvoiceLookup, Szamlazzhu};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<Option<String>> {
    let invoice = Invoice::new().order_number("ORDER-1");

    match szamlazzhu.generate_invoice(&invoice).await {
        Ok(created) => Ok(created.invoice_number().map(str::to_owned)),

        Err(Error::Connection(error)) if error.is_timeout() => {
            // The invoice may exist: look for it before trying again.
            let existing = szamlazzhu
                .invoice_data(&InvoiceLookup::order_number("ORDER-1"), false)
                .await;

            Ok(existing
                .ok()
                .and_then(|data| data.invoice_number().map(str::to_owned)))
        }

        Err(error) => Err(error.into()),
    }
}
```

A receipt has a `call_id` for the same purpose: see [Avoiding a duplicate](receipts.md#avoiding-a-duplicate).

### A session id that could not be kept

A cache that fails never fails a request either: the client logs a warning, and szamlazz.hu starts a new session. The `Error::SessionStore` of earlier versions is deprecated, and the client no longer returns it. See [The session](connection.md#the-session).

### A file that could not be stored

Storing a PDF or an answer never fails a request, because the document exists at szamlazz.hu by then. See [Stored files](stored-files.md#when-a-file-cannot-be-stored).
