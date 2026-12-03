# Configuration

The service provider reads the package's settings from the environment when the application starts. There is no configuration file to publish: your application overrides a setting in its `with_config` callback.

## Registering the provider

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

The provider registers the `Szamlazzhu` client as a singleton, which your handlers receive as `Inject<Szamlazzhu>`.

## Environment variables

The variable names are those of the PHP package, so an existing `.env` keeps working.

```env
SZAMLAZZHU_API_KEY=your-agent-key
SZAMLAZZHU_DOWNLOAD_PDF=true
SZAMLAZZHU_SAVE_PDF=true
SZAMLAZZHU_TIMEOUT=30
SZAMLAZZHU_SESSION_DRIVER=cache
```

| Variable | What it sets | Default |
| --- | --- | --- |
| `SZAMLAZZHU_API_KEY` | The Számla Agent key of your szamlazz.hu account. | empty |
| `SZAMLAZZHU_API_URL` | The address of the Számla Agent endpoint. | `https://www.szamlazz.hu/szamla/` |
| `SZAMLAZZHU_DOWNLOAD_PDF` | Whether szamlazz.hu sends the PDF of a document it creates. | `true` |
| `SZAMLAZZHU_RESPONSE_TYPE` | The form of the answer to an invoice request: `1` for text, `2` for XML. | `1` |
| `SZAMLAZZHU_TIMEOUT` | How many seconds to wait for an answer. | `30` |
| `SZAMLAZZHU_CONNECT_TIMEOUT` | How many seconds to wait for the connection. `0` keeps the HTTP client's own limit. | `0` |
| `SZAMLAZZHU_AGGREGATOR` | The name of the aggregator the requests come through. | empty |
| `SZAMLAZZHU_SAVE_PDF` | Whether the client [stores the PDF](stored-files.md) of a document szamlazz.hu sends. | `true` |
| `SZAMLAZZHU_SAVE_RESPONSE_XML` | Whether the client stores every answer of the Számla Agent. | `false` |
| `SZAMLAZZHU_STORAGE_DISK` | The storage disk of the stored files. | the default disk |
| `SZAMLAZZHU_SESSION_DRIVER` | Where the [session id](connection.md#the-session) is kept: `cache`, or `none`. | `cache` |
| `SZAMLAZZHU_SESSION_CACHE_STORE` | The cache store that keeps the session id. | the default store |
| `SZAMLAZZHU_CERT_PATH` | A PEM file of the [certificate authorities](connection.md#a-certificate-file-of-your-own) the client trusts. | unset |

A value the package cannot read, such as `SZAMLAZZHU_RESPONSE_TYPE=3`, stops the application's startup and names the variable.

## Overriding settings in code

`with_config` runs after the provider has read the environment, so it changes single settings. Four settings have no variable and are set only here: the directories of the stored files (`storage_pdf_path`, `storage_xml_path`), and the prefix and the lifetime of the session id's cache key (`session_cache_prefix`, `session_ttl`).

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

## Reading the settings

The settings are a section of the application's configuration:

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

## The response type

With a text response (`1`), szamlazz.hu answers an invoice request with the document's details in the response headers and its PDF as the body. With an XML response (`2`), the body is an XML document that holds the PDF as base64 text. The client reads both into the same `InvoiceResponse`, so the setting only matters when you [store the answers](stored-files.md#the-answers).

The setting applies to the invoice requests. A payment is always answered as text, and an invoice data query, a receipt request and a taxpayer query are always answered with an XML document.

## Coming from the PHP package

Some settings of the PHP package are not there, or read differently. See [Coming from the PHP package](coming-from-php.md#settings).
