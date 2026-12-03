# További számlakérések

A bizonylat kiállításán túl a kliens sztornóz egy számlát, jóváírást rögzít rajta, töröl egy díjbekérőt, és lekérdezi egy számla adatait és PDF-jét.

## Számla sztornózása

A sztornó számla megnevezi a számlát, amelyet érvénytelenít. A dátumai, a megjegyzése és a számlaképe elhagyható:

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

A válasz `InvoiceResponse`, mint a kiállított számlánál: a sztornó számla száma, végösszegei és PDF-je.

## Jóváírás rögzítése

A jóváírási kérés megnevezi a számlát, és legfeljebb öt jóváírást tartalmaz; mindegyiknek megvan a napja, az összege és a fizetési módja:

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

A jóváírás fizetési módja átutalás, hacsak mást nem adsz meg. A jóváírások hozzáadódnak azokhoz, amelyeket a szamlazz.hu a számlához már nyilvántart; az `additive(false)` hatására felváltják őket. A hatodik jóváírás `Error::TooManyCreditNotes` hibával buktatja el a kérést, mielőtt bármi elmenne.

## Díjbekérő törlése

A díjbekérő a számával törölhető, vagy annak a rendelésnek a számával, amelyhez kiállították:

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

## Számla lekérdezése

A számlát a számával, a rendelésének számával vagy a külső azonosítójával keresheted meg:

```rust
use netipar_szamlazzhu::InvoiceLookup;

let by_number = InvoiceLookup::number("E-TESZT-2026-001");
let by_order = InvoiceLookup::order_number("ORDER-1");
let by_external_id = InvoiceLookup::external_id("shop-42");
# assert_ne!(by_number, by_order);
# assert_ne!(by_order, by_external_id);
```

Az üres külső azonosító `Error::ExternalIdEmpty` hibával buktatja el a kérést, mielőtt bármi elmenne.

### Egy számla adatai

Az `invoice_data` azt az XML-dokumentumot adja vissza, amelyben a szamlazz.hu a számlát leírja: a fejlécét, az eladót és a vevőt, a tételeket és az összegeket. `true` értékkel a PDF is megérkezik vele:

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

A csomag a dokumentumot nem olvassa be saját típusokba: az `xml()` a válasz úgy, ahogy megérkezett, annak az XML-olvasónak, amelyet az alkalmazásod használ.

### Egy számla PDF-je

Az `invoice_pdf` csak a PDF-et adja vissza, bármit mond is a `SZAMLAZZHU_DOWNLOAD_PDF`:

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

Mindkét lekérdezés [eltárolja a kapott PDF-et](mentett-fajlok.md), ahogy a kiállított számla is.
