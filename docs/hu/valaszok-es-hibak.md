# Válaszok és hibák

A kliens minden kérése `Result`-ot ad vissza: a szamlazz.hu válaszát egy típusba olvasva, vagy egy `Error`-t, amely megmondja, mi állította meg a kérést.

## A válaszok

| Kérés | Válasz |
| --- | --- |
| `generate_invoice`, `generate_reverse_invoice`, `pay_invoice`, `invoice_pdf` | [`InvoiceResponse`](szamlak.md#a-válasz) |
| `invoice_data` | [`InvoiceData`](tovabbi-szamlakeresek.md#egy-számla-adatai) |
| `delete_proforma` | semmi: a kérés sikerült, vagy hibával megállt |
| `generate_receipt`, `generate_reverse_receipt`, `send_receipt`, `receipt_data` | [`ReceiptResponse`](nyugtak.md#a-válasz) |
| `taxpayer` | [`TaxpayerResponse`](adozo-lekerdezes.md#a-válasz) |

A számla- és a nyugtaválasz `Debug` kimenete a PDF és az XML méretét mutatja, nem a tartalmát.

### Számla, amelyet a szamlazz.hu nem tudott e-mailben elküldeni

Ha a szamlazz.hu elkészíti a számlát, de nem tudja e-mailben elküldeni a vevőnek, a kérés nem bukik el: a számla létezik. A `notification_failed()` megmondja, hogy ez történt, a kliens pedig figyelmeztetést naplóz.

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

## A hibák

Az `Error` egyetlen enum. Az üzenetei magyarok, ahogy a szamlazz.hu SDK-jában.

### Mielőtt bármi elmenne

| Hiba | Mikor | Üzenet |
| --- | --- | --- |
| `SimpleItemsNotAllowed` | Szállítólevél vagy helyesbítő számla kér egyszerűsített tételeket. | `Egyszerűsített számlaképet szállítólevél és helyesbítő számla esetén nem lehet használni` |
| `XmlNotValid` | Egy érték olyan karaktert tartalmaz, amelyet az XML nem tud hordozni, például vezérlőkaraktert. Az `element` megnevezi az XML-elemet. | `Az összeállított XML nem érvényes: …` |
| `ExternalIdEmpty` | A külső azonosító szerinti lekérdezés azonosítója üres. | `A külső számlaazonosító üres` |
| `TooManyCreditNotes` | Egy jóváírási kérés vagy egy nyugta ötnél több jóváírást tartalmaz. | `Egy kérésben legfeljebb 5 jóváírás rögzíthető` |
| `TooManyAttachments` | Egy számlához ötnél több csatolmány tartozik. | `Egy számlához legfeljebb 5 fájl csatolható` |
| `Certificate` | A beállításokban megadott [tanúsítványfájl](kapcsolat.md#saját-tanúsítványfájl) nem használható. | `A megadott certifikációs fájl nem használható …` |

### Útközben

| Hiba | Mikor | Üzenet |
| --- | --- | --- |
| `Connection` | A kérés nem érte el a szamlazz.hu-t, a válasz nem érkezett meg időben, vagy a kérést így nem lehetett elküldeni. A HTTP-kliens hibáját tartalmazza. | `Sikertelen kapcsolódás - …` |

### A válaszban

| Hiba | Mikor | Üzenet |
| --- | --- | --- |
| `Agent` | A Számla Agent elutasította a kérést. Az agent hibakódját és üzenetét tartalmazza. | `Agent hiba: [57], …` |
| `TaxpayerQuery` | Az adózó lekérdezését elutasították. A kódja szó. | `Agent hiba: [INVALID_REQUEST], …` |
| `SystemDown` | A szamlazz.hu karbantartás alatt áll. | `Az oldal jelenleg karbantartás alatt áll. Kérjük, látogass vissza pár perc múlva.` |
| `EmptyResponse` | A válasznak nincs törzse. | `A Számla Agent válaszában nincs tartalom!` |
| `InvalidResponse` | A válasz nem a Számla Agenttől származik, hanem például egy proxy hibaoldala. | `Érvénytelen válasz!` |
| `ResponseXml` | A válasz XML-je nem olvasható. | `A válasz XML feldolgozása sikertelen: …` |

A Számla Agent az elutasítást a `szlahu_error` válaszfejlécekben közli, vagy csak az XML-törzsben, ahogy a sikertelen lekérdezésnél teszi. A kliens mindkettőt `Error::Agent` hibába olvassa.

## Egy hiba kezelése

Az `Error` nem kimerítő, ezért a rajta végzett `match`-nek kell egy ág azokra a hibákra is, amelyeket egy későbbi verzió ad hozzá:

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

A hiba `laravel::Error`-rá konvertálható, így a handler `?`-lel adja vissza.

### Az agent hibakódja

Az `Error::Agent` a Számla Agent kódját tartalmazza, ha az számot küldött, és az üzenetét úgy, ahogy a szamlazz.hu írta:

```rust
use netipar_szamlazzhu::Error;

let error = Error::Agent {
    code: Some(57),
    message: "Hiányzó adat".to_owned(),
};

assert_eq!(error.to_string(), "Agent hiba: [57], Hiányzó adat");
```

### Kérés, amely talán megérkezett

Az `Error::Connection` nem mondja meg, megkapta-e a szamlazz.hu a kérést. Ha a válasz nem érkezett meg időben, a szamlazz.hu ettől még elkészíthette a bizonylatot, és a kérés újraküldése egy másodikat hozna létre.

Adj minden számlának `order_number`-t a saját rendelésed számával, és ez alapján kérdezd le a számlát, mielőtt újra elküldenéd a kérést:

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

A nyugtánál ugyanerre a `call_id` szolgál: lásd [Duplikáció elkerülése](nyugtak.md#duplikáció-elkerülése).

### Munkamenet-azonosító, amelyet nem lehetett megőrizni

A hibázó cache sem buktat el soha egy kérést: a kliens figyelmeztetést naplóz, a szamlazz.hu pedig új munkamenetet kezd. A korábbi verziók `Error::SessionStore` hibája elavult, a kliens már nem adja vissza. Lásd: [A munkamenet](kapcsolat.md#a-munkamenet).

### Fájl, amelyet nem lehetett eltárolni

A PDF vagy a válasz mentése soha nem buktat el egy kérést, mert a bizonylat addigra már létezik a szamlazz.hu-n. Lásd: [Mentett fájlok](mentett-fajlok.md#ha-egy-fájl-nem-tárolható).
