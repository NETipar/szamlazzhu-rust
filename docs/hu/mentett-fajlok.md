# Mentett fájlok

A kliens kétféle fájlt tart az alkalmazásod egy [tárolólemezén](https://laravel.com/rust/docs/filesystem): a bizonylatok PDF-jeit, és ha kéred, a Számla Agent válaszait.

## A PDF-ek

A kliens minden PDF-et eltárol, amelyet a szamlazz.hu küld, `szamlazzhu/pdf/<szám>.pdf` néven. Ez vonatkozik a kiállított és a sztornózott számlára, a kiállított és a sztornózott nyugtára, és arra a PDF-re is, amelyet egy lekérdezés ad vissza. A válasz megmondja, hová került a fájl:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{Invoice, Szamlazzhu};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<Option<String>> {
    let created = szamlazzhu.generate_invoice(&Invoice::new()).await?;

    // Some("szamlazzhu/pdf/E-TESZT-2026-001.pdf")
    Ok(created.stored_pdf().map(str::to_owned))
}
```

Az útvonal a lemezhez képest értendő, így a lemez saját függvényei olvassák be a fájlt, szolgálják ki letöltésként, vagy adnak hozzá ideiglenes URL-t:

```rust
use laravel::storage::{self, FileResponse};

pub async fn download() -> laravel::Result<FileResponse> {
    Ok(storage::download("szamlazzhu/pdf/E-TESZT-2026-001.pdf")?.name("Invoice.pdf"))
}
```

Ha a `SZAMLAZZHU_DOWNLOAD_PDF` ki van kapcsolva, nincs mit eltárolni, mert a szamlazz.hu nem küld PDF-et. Ha a PDF-et csak a válaszban szeretnéd megkapni, mentés nélkül, állítsd a `SZAMLAZZHU_SAVE_PDF`-et `false`-ra.

## A válaszok

A `SZAMLAZZHU_SAVE_RESPONSE_XML` bekapcsolásával a kliens a Számla Agent minden válaszát eltárolja, az elutasításokat is, hogy utánanézhess, mit válaszolt a szamlazz.hu. A fájl neve abból áll, amiről a válasz szól, a válasz formájából és az érkezés idejéből, UTC szerint:

```text
szamlazzhu/xml/response-invoice-text-2026-02-09_14-30-00.xml
szamlazzhu/xml/response-error-invoice-text-2026-02-09_14-31-12.xml
szamlazzhu/xml/response-receipt-xml-2026-02-09_14-32-40.xml
szamlazzhu/xml/response-taxpayer-xml-2026-02-09_14-33-05.xml
```

Az XML-válasz úgy kerül a fájlba, ahogy megérkezett. A szöveges válasznak nincs saját dokumentuma, ezért a kliens a fejléceit és a törzsét írja egybe; a PDF-törzs base64 szövegként szerepel:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<response>
  <headers>
    <szlahu_szamlaszam>E-TESZT-2026-001</szlahu_szamlaszam>
    <content-type>application/pdf</content-type>
  </headers>
  <body>JVBERi0xLjQ=</body>
</response>
```

A munkamenet-süti kimarad a fájlból. Minden más benne van, amit a szamlazz.hu válaszolt, a bizonylat is, ezért a válaszokat csak ott tárold, ahol ezek az adatok őrizhetők.

## A lemez és a könyvtárak

A fájlok az alkalmazás alapértelmezett lemezére kerülnek, amelyet a `FILESYSTEM_DISK` nevez meg. A `SZAMLAZZHU_STORAGE_DISK` másik lemezt ad meg. A könyvtárakat a `storage_pdf_path` és a `storage_xml_path` beállítás adja, amelyeket az alkalmazásod a `with_config`-ban állít be:

```rust
use laravel::Application;
use netipar_szamlazzhu::{SzamlazzhuConfig, SzamlazzhuServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .with_config(|config, _| {
        let szamlazzhu = config.section_mut::<SzamlazzhuConfig>();

        szamlazzhu.storage_disk = Some("s3".to_owned());
        szamlazzhu.storage_pdf_path = "invoices".to_owned();
        szamlazzhu.storage_xml_path = "invoices/answers".to_owned();
    })
    .create();
# assert_eq!(
#     app.config().section::<SzamlazzhuConfig>().storage_disk.as_deref(),
#     Some("s3"),
# );
```

Olyan környezetben, ahol a helyi lemez nem éli túl a telepítést, tartsd a fájlokat objektumtároló lemezen.

## Ha egy fájl nem tárolható

A fájl mentése soha nem buktat el egy kérést. Mire a kliens eltárolná a PDF-et, a bizonylat már létezik a szamlazz.hu-n, és az alkalmazásodnak kell a száma, bármi történik is a fájllal. Ezért ha a lemez hiányzik vagy nem írható:

- a kérés sikeres, a válasz tartalmazza a bizonylat számát és a PDF-jét,
- a `stored_pdf()` értéke `None`,
- a kliens hibaként naplózza a sikertelenséget, a fájl útvonalával.

Ellenőrizd a `stored_pdf()`-et ott, ahol az alkalmazásod a mentett fájlra támaszkodik:

```rust
use laravel::container::Inject;
use laravel::storage;
use netipar_szamlazzhu::{Invoice, Szamlazzhu};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let created = szamlazzhu.generate_invoice(&Invoice::new()).await?;
    let number = created.invoice_number().unwrap_or_default().to_owned();

    if let (None, Some(pdf)) = (created.stored_pdf(), created.pdf()) {
        // The package's disk failed: keep the PDF somewhere else.
        storage::disk("local")?
            .put(&format!("fallback/{number}.pdf"), pdf)
            .await?;
    }

    Ok(number)
}
```

## A tesztjeidben

A kliens a [hamisított válasz](teszteles.md) PDF-jét is eltárolja. Hamisítsd a lemezt, és a mentett fájlra írj állítást:

```rust
use laravel::http::client;
use laravel::storage;
use laravel::testing::prelude::*;

# async fn example(app: Application) -> laravel::Result<()> {
let disk = storage::fake("local")?;

let _http = client::fake().with(
    "www.szamlazz.hu/*",
    client::response()
        .header("szlahu_szamlaszam", "E-TESZT-2026-001")
        .header("content-type", "application/pdf")
        .body("%PDF-1.4"),
);

app.post("/invoices").await.assert_ok();

disk.assert_contents("szamlazzhu/pdf/E-TESZT-2026-001.pdf", "%PDF-1.4")
    .await;
# Ok(()) }
```
