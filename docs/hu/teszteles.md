# Tesztelés

A kliens a keretrendszer [HTTP-kliensén](https://laravel.com/rust/docs/http-client) keresztül küldi a kéréseit, így az alkalmazásod tesztjeiben a `client::fake()` válaszol rájuk: egyetlen teszt sem beszél a szamlazz.hu-val.

## A szamlazz.hu hamisítása

Válaszolj hamis válasszal minden kérésre, amely a szamlazz.hu-hoz megy, és bukjon el a teszt minden más kimenő kérésen:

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

## A hamisítandó válaszok

### Kiállított számla

A szamlazz.hu a számlakérésre a bizonylat adataival válaszol a `szlahu_*` válaszfejlécekben, a törzs pedig a PDF:

| Fejléc | Amit a kliens kiolvas belőle |
| --- | --- |
| `szlahu_szamlaszam` | `invoice_number()` |
| `szlahu_id` | `invoice_id()` |
| `szlahu_nettovegosszeg`, `szlahu_bruttovegosszeg` | `net_total()`, `gross_total()` |
| `szlahu_kintlevoseg` | `receivables()` |
| `szlahu_vevoifiokurl` | `buyer_account_url()`, százalékkódolva |
| `content-type: application/pdf` | A törzs a PDF. |

A válaszhoz legalább egy `szlahu_*` fejléc és egy törzs kell, különben a kliens elutasítja.

### Elutasított kérés

Az elutasítás a fejlécekben hordozza a hibát. Az üzenet százalékkódolt, a szóköz helyén `+` áll:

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

A többi hibának saját hamisítványa van: a `szlahu_down: true` fejléc a karbantartás alatt álló szamlazz.hu, a `client::failed_connection()` pedig a kérés, amely soha nem érkezik meg.

### Számla lekérdezése

Az `invoice_data` kérésre a számla XML-je a válasz, a számla számával a `szlahu_szamlaszam` fejlécben, és ha kérted, a PDF-jével base64 szövegként egy `pdf` elemben:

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

A sikertelen lekérdezésre másfajta dokumentum a válasz, amely maga mondja meg a hibát, hibafejlécek nélkül. A kliens `Error::Agent` hibával áll meg, amelynek a kódja itt `7`:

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

### Nyugta

A nyugtakérésre olyan XML-dokumentum a válasz, amely megmondja, sikerült-e:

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

### Adózó

Az adózó lekérdezésére a NAV dokumentuma a válasz. A lekérdezés akkor sikerült, ha a `funcCode` értéke `OK`:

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

## Állítások arról, ami elment

Minden kérés fájlként küldi el az XML-dokumentumát, a saját űrlapmezőjében:

| Kérés | Űrlapmező |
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

A fájl neve a mező neve `.xml` végződéssel. A számla csatolmányai `attachfile1`-től `attachfile5`-ig követik.

Ha azt szeretnéd ellenőrizni, mit tartalmaz egy dokumentum, olvasd ki a fájlt abból a kérésből, amelyet a hamisítvány rögzített. Az XML-elemek a Számla Agent magyar neveit viselik:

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

## A mentett PDF-ek

A kliens a hamisított válasz PDF-jét ugyanúgy eltárolja, mint a valódiét. Hamisítsd a lemezt a `storage::fake`-kel, és a fájlra írj állítást, ahogy a [Mentett fájlok](mentett-fajlok.md#a-tesztjeidben) mutatja, vagy kapcsold ki a mentést minden tesztre az alkalmazásod `src/testing.rs` fájljában:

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

## A munkamenet

A munkamenet-azonosító az alkalmazás cache-ében él, amely a tesztekben a memóriában van. Egy teszt két kérése osztozik a munkameneten; két teszt soha.
