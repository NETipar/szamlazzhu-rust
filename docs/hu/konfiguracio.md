# Konfiguráció

A service provider az alkalmazás indulásakor a környezetből olvassa fel a csomag beállításait. Nincs publikálandó konfigurációs fájl: egy beállítást az alkalmazás `with_config` callbackjében írsz felül.

## A provider regisztrálása

```rust
use laravel::Application;
use netipar_szamlazzhu::SzamlazzhuServiceProvider;

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .create();
# assert!(app.config().section::<netipar_szamlazzhu::SzamlazzhuConfig>().save_pdf);
```

A provider a `Szamlazzhu` klienst singletonként regisztrálja; a handlerek `Inject<Szamlazzhu>` formában kapják meg.

## Környezeti változók

A változónevek megegyeznek a PHP-csomagéval, így a meglévő `.env` tovább működik.

```env
SZAMLAZZHU_API_KEY=your-agent-key
SZAMLAZZHU_DOWNLOAD_PDF=true
SZAMLAZZHU_SAVE_PDF=true
SZAMLAZZHU_TIMEOUT=30
SZAMLAZZHU_SESSION_DRIVER=cache
```

| Változó | Mit állít be | Alapérték |
| --- | --- | --- |
| `SZAMLAZZHU_API_KEY` | A szamlazz.hu-fiókod Számla Agent kulcsa. | üres |
| `SZAMLAZZHU_API_URL` | A Számla Agent végpontjának címe. | `https://www.szamlazz.hu/szamla/` |
| `SZAMLAZZHU_DOWNLOAD_PDF` | Elküldi-e a szamlazz.hu az elkészült bizonylat PDF-jét. | `true` |
| `SZAMLAZZHU_RESPONSE_TYPE` | A számlakérésre adott válasz formája: `1` szöveges, `2` XML. | `1` |
| `SZAMLAZZHU_TIMEOUT` | Hány másodpercig vár a kliens a válaszra. | `30` |
| `SZAMLAZZHU_CONNECT_TIMEOUT` | Hány másodpercig vár a kapcsolat felépülésére. A `0` a HTTP-kliens saját korlátját hagyja érvényben. | `0` |
| `SZAMLAZZHU_AGGREGATOR` | Az aggregátor neve, amelyen át a kérések érkeznek. | üres |
| `SZAMLAZZHU_SAVE_PDF` | [Eltárolja-e](mentett-fajlok.md) a kliens a szamlazz.hu-tól kapott PDF-et. | `true` |
| `SZAMLAZZHU_SAVE_RESPONSE_XML` | Eltárolja-e a kliens a Számla Agent minden válaszát. | `false` |
| `SZAMLAZZHU_STORAGE_DISK` | A mentett fájlok tárolólemeze. | az alapértelmezett lemez |
| `SZAMLAZZHU_SESSION_DRIVER` | Hol él a [munkamenet-azonosító](kapcsolat.md#a-munkamenet): `cache` vagy `none`. | `cache` |
| `SZAMLAZZHU_SESSION_CACHE_STORE` | A munkamenet-azonosítót őrző cache store. | az alapértelmezett store |
| `SZAMLAZZHU_CERT_PATH` | PEM-fájl azokkal a [hitelesítésszolgáltatókkal](kapcsolat.md#saját-tanúsítványfájl), amelyekben a kliens megbízik. | nincs |

Az olyan érték, amelyet a csomag nem tud értelmezni, például a `SZAMLAZZHU_RESPONSE_TYPE=3`, megállítja az alkalmazás indulását, és megnevezi a változót.

## Beállítások felülírása kódból

A `with_config` azután fut, hogy a provider felolvasta a környezetet, így egyes beállításokat külön is módosíthat. Négy beállításnak nincs változója, ezek csak itt állíthatók: a mentett fájlok könyvtárai (`storage_pdf_path`, `storage_xml_path`), valamint a munkamenet-azonosító cache-kulcsának előtagja és élettartama (`session_cache_prefix`, `session_ttl`).

```rust
use std::time::Duration;

use laravel::Application;
use netipar_szamlazzhu::{ResponseType, SzamlazzhuConfig, SzamlazzhuServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .with_config(|config, _| {
        let szamlazzhu = config.section_mut::<SzamlazzhuConfig>();

        szamlazzhu.response_type = ResponseType::Xml;
        szamlazzhu.storage_pdf_path = "invoices".to_owned();
        szamlazzhu.session_ttl = Duration::from_secs(1800).into();
    })
    .create();
# let config = app.config().section::<SzamlazzhuConfig>();
# assert_eq!(config.response_type, ResponseType::Xml);
# assert_eq!(config.storage_pdf_path, "invoices");
# assert_eq!(config.storage_xml_path, "szamlazzhu/xml");
# assert_eq!(config.session_cache_prefix, "szamlazzhu_session_");
```

## A beállítások kiolvasása

A beállítások az alkalmazás konfigurációjának egy szekcióját adják:

```rust
use laravel::Application;
use netipar_szamlazzhu::{SzamlazzhuConfig, SzamlazzhuServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
#     .with_env("SZAMLAZZHU_API_KEY", "secret-agent-key")
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .create();

let config = app.config().section::<SzamlazzhuConfig>();

assert_eq!(config.api_url, "https://www.szamlazz.hu/szamla/");

// The API key never shows in the debug output.
assert!(!format!("{config:?}").contains("secret-agent-key"));
```

## A válasz típusa

Szöveges válasznál (`1`) a szamlazz.hu a számlakérésre a bizonylat adatait a válaszfejlécekben, a PDF-et a törzsben küldi. XML-válasznál (`2`) a törzs egy XML-dokumentum, amely a PDF-et base64 szövegként tartalmazza. A kliens mindkettőt ugyanabba az `InvoiceResponse`-ba olvassa, így a beállításnak csak akkor van jelentősége, ha [a válaszokat is mented](mentett-fajlok.md#a-válaszok).

A beállítás a számlakérésekre vonatkozik. A jóváírás rögzítésére mindig szöveges válasz érkezik; a számlaadatok lekérdezésére, a nyugtakérésekre és az adózó lekérdezésére mindig XML-dokumentum.

## Áttérés a PHP-csomagról

A PHP-csomag néhány beállítása itt nincs meg, vagy másképp értendő. Lásd: [Áttérés a PHP-csomagról](atteres-a-php-csomagrol.md#beállítások).
