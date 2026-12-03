# Áttérés a PHP-csomagról

Ez a csomag a [`netipar/szamlazzhu`](https://github.com/NETipar/szamlazzhu) Laravel PHP-csomag Rust-portja. Ugyanazokat a kéréseket küldi, és a beállításai megtartották a nevüket. Ez az útmutató azt sorolja fel, ami másképp olvasandó.

## A kliens

A PHP-csomag `Client` osztálya itt a `Szamlazzhu`, amelyet a handler `Inject<Szamlazzhu>` formában kap meg. A kérések snake case-ben megtartották a nevüket, ezekkel az eltérésekkel:

| PHP-csomag | Ez a csomag |
| --- | --- |
| `generateInvoice`, `generatePrePaymentInvoice`, `generateFinalInvoice`, `generateCorrectiveInvoice`, `generateProforma`, `generateDeliveryNote` | `generate_invoice`; a bizonylat fajtáját a konstruktora adja |
| `generateReverseInvoice` | `generate_reverse_invoice` |
| `payInvoice` | `pay_invoice` |
| `deleteProforma` | `delete_proforma` |
| `getInvoiceData` | `invoice_data` |
| `getInvoicePdf` | `invoice_pdf` |
| `generateReceipt`, `generateReverseReceipt`, `sendReceipt` | `generate_receipt`, `generate_reverse_receipt`, `send_receipt` |
| `getReceiptData`, `getReceiptPdf` | `receipt_data`: a kettő ugyanazt a kérést küldi |
| `getTaxPayer` | `taxpayer` |
| `addCustomHeader` | `with_header`, amely a kliens másolatát adja |

## A bizonylatok

- **Egyetlen számlatípus.** Az `Invoice` áll a PHP-csomag `Invoice`, `PrePaymentInvoice`, `FinalInvoice`, `CorrectiveInvoice`, `Proforma` és `DeliveryNote` osztálya helyett. A fajtát a konstruktor adja: `Invoice::new()`, `Invoice::prepayment()`, `Invoice::final_invoice()`, `Invoice::corrective()`, `Invoice::proforma()`, `Invoice::delivery_note()`.
- **Nincs fejlécobjektum.** A `getHeader()` mezői magán a bizonylaton vannak: a `$invoice->getHeader()->setPaymentMethod(...)` itt `invoice.payment_method(...)`.
- **Builderek.** A bizonylat mezői privátak. A setter átveszi a bizonylatot, és visszaadja; a neve a mező neve `set` nélkül: a `setIssueDate` itt `issue_date`, az `addItem` itt `item`.
- **A kérésnek saját típusa van.** A sztornó számla egy `ReverseInvoice`, amely megnevezi a számlát; a jóváírás egy `InvoicePayment` a maga `InvoiceCreditNote`-jaival; az e-mailben küldött nyugta egy `ReceiptEmail`; a lekérdezés pedig `InvoiceLookup`-ot, `ProformaLookup`-ot vagy `ReceiptLookup`-ot kap a szöveg és a `LookupType` helyett.
- **Dátumok és összegek.** A dátum `laravel::time::civil::Date`, nem szöveg, az összeg `laravel::numeric::Decimal`, nem lebegőpontos szám.
- **Az áfakulcs.** A `VatRate::percent(27)` bármilyen százalékot elfogad; a kódok variánsok, például a `VatRate::Aam`.
- **Csatolmányok.** Az `addAttachment($path)` itt `attachment(Attachment::from_path(path))`, a keretrendszer `Attachment` típusával, amely memóriában lévő fájlt is hordoz.

```rust
use laravel::time::civil::date;
use netipar_szamlazzhu::{Invoice, InvoiceItem, PaymentMethod, VatRate};

let invoice = Invoice::proforma()
    .issue_date(date(2026, 2, 9))
    .payment_method(PaymentMethod::BankTransfer)
    .item(InvoiceItem::new().name("Product name").vat(VatRate::percent(27)));
# assert_eq!(invoice.kind(), netipar_szamlazzhu::InvoiceKind::Proforma);
```

Azok az API-k, amelyeket a PHP-csomag README-je elavultként sorol fel, nincsenek portolva.

## A válaszok

A PHP-csomag minden kérésre `ApiResponse`-szal válaszol. Itt a kérés `Result`-ot ad vissza, és minden válaszfajtának saját típusa van:

| PHP-csomag | Ez a csomag |
| --- | --- |
| `isSuccess()`, `isFailed()` | A `Result`: `Ok` vagy `Err`. |
| `getErrorCode()`, `getErrorMsg()`, a kivételek | Az `Error`, például `Error::Agent { code, message }`. |
| `getDocumentNumber()` | `invoice_number()` vagy `receipt_number()` |
| `getPdfFile()`, `toPdf()` | `pdf()` |
| `toXml()` | `xml()` azokon a válaszokon, amelyek XML-dokumentumok |
| `toArray()`, `toJson()` | Nincs: az `xml()`-t az alkalmazásod XML-olvasójával olvasd. |

A számla adatai, a nyugta tételei és az adózó adatai nem kerülnek tömbökbe vagy típusokba: az `xml()` a választ úgy adja, ahogy megérkezett.

## A hibák

A PHP-csomag kivételosztályai itt egyetlen `Error` enum variánsai. Az üzeneteik ugyanazok a magyar üzenetek.

| PHP-csomag | Ez a csomag |
| --- | --- |
| `ConnectionException` | `Error::Connection` |
| `ResponseException` | `Error::Agent`, `Error::TaxpayerQuery`, `Error::SystemDown`, `Error::EmptyResponse`, `Error::InvalidResponse`, `Error::ResponseXml` |
| `ValidationException` | `Error::SimpleItemsNotAllowed`, `Error::ExternalIdEmpty` |
| Az `addAttachment` `InvalidArgumentException`-je | `Error::TooManyAttachments`, a kérés küldésekor |
| `XmlBuildException` | `Error::XmlNotValid` |

Három eset itt hibával áll meg, a PHP-csomagban viszont átmegy:

- Az ötnél több jóváírás `Error::TooManyCreditNotes` hibát ad: a PHP-csomag megtartja az első ötöt, a többit eldobja.
- A kérés küldésekor beolvashatatlan csatolmány `Error::Connection` hibát ad: a PHP-csomag kihagyja, és figyelmeztetést naplóz.
- A beolvashatatlan tanúsítványfájl `Error::Certificate` hibát ad: a PHP-csomag figyelmen kívül hagyja.

## Beállítások

A `SZAMLAZZHU_*` változók megtartották a nevüket és az alapértéküket, ezekkel az eltérésekkel:

| Beállítás | Eltérés |
| --- | --- |
| `SZAMLAZZHU_SESSION_DRIVER` | `cache` vagy `none`. A `file` és a `database` driver nincs meg: a keretrendszer cache-ének saját adatbázis- és Redis-store-ja van. A `null`-t `none`-ként írd, mert a környezet a `null`-t hiányzó értékként olvassa. |
| `SZAMLAZZHU_SESSION_DISK`, `SZAMLAZZHU_SESSION_TABLE` | Nincs meg, ahogy a migráció sem. |
| `SZAMLAZZHU_STORAGE_DISK` | Nélküle a fájlok az alkalmazás alapértelmezett lemezére kerülnek, nem mindig a `local`-ra. |
| `SZAMLAZZHU_SAVE_REQUEST_XML` | Nincs meg. A kérés tartalmazza az API-kulcsot, és a PHP-csomag sem tárolja el. |
| `SZAMLAZZHU_LOG_CHANNEL` | Nincs meg. A kliens a `netipar_szamlazzhu` cél alatt naplóz, amelyet a `LOG_LEVEL` szűr. |
| `storage.pdf_path`, `storage.xml_path`, `session.cache_prefix`, `session.ttl` | A `SzamlazzhuConfig` `storage_pdf_path`, `storage_xml_path`, `session_cache_prefix` és `session_ttl` mezői, a `with_config`-ban állíthatók. |

Nincs publikálandó konfigurációs fájl, és nincs facade: lásd [Konfiguráció](konfiguracio.md).

## Mentett fájlok

- A mentett válaszból kimarad a munkamenet-süti, az XML-válasz pedig úgy kerül a fájlba, ahogy megérkezett, a válaszfejlécek nélkül, amelyeket a PHP-csomag hozzátesz.
- Az a fájl, amelyet nem lehet eltárolni, nem buktatja el a kérést, és a válasz `stored_pdf()` metódusa megmondja, eltárolódott-e a PDF.

## Ami a két csomagban közös

A kérésdokumentumok azonosak: ennek a csomagnak a tesztjei minden kérést összevetnek azzal az XML-lel, amelyet a PHP-csomag ugyanarra a bizonylatra küld.
