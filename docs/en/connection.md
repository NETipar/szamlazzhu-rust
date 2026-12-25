# The connection

The client talks to szamlazz.hu through the framework's [HTTP client](https://laravel.com/rust/docs/http-client). This guide covers what it sends besides the request itself, and what it writes to the log.

## Timeouts

`SZAMLAZZHU_TIMEOUT` is how many seconds the client waits for an answer, `30` by default. `SZAMLAZZHU_CONNECT_TIMEOUT` is how many seconds it waits for the connection; `0`, the default, keeps the HTTP client's own limit.

A request that times out fails with `Error::Connection`. szamlazz.hu may have received it all the same: see [A request that may have arrived](answers-and-errors.md#a-request-that-may-have-arrived).

## The session

szamlazz.hu answers a request with a session cookie, and a request that sends the cookie back does not sign in again. The client keeps the session id in the application's [cache](https://laravel.com/rust/docs/cache) for an hour, under a key that holds the SHA-256 hash of the API key, never the key itself.

- `SZAMLAZZHU_SESSION_DRIVER`: `cache`, or `none` to start a new session with every request.
- `SZAMLAZZHU_SESSION_CACHE_STORE`: the cache store that keeps the session id. Without it, the default store does.
- `session_cache_prefix`, `session_ttl`: the prefix of the cache key and the lifetime of the session id, set in [`with_config`](configuration.md#overriding-settings-in-code).

A session id that cannot be read or written never fails the request: the client logs a warning, and szamlazz.hu starts a new session. Once szamlazz.hu has answered, the document exists, so you get its number whatever happens to the cache.

## Custom headers

`with_header` gives a copy of the client that sends a header of its own with every request. The client your handlers share stays as it is:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{Invoice, Szamlazzhu};

pub async fn store(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<()> {
    szamlazzhu
        .with_header("X-Partner", "acme")
        .with_header("X-Request-Id", "42")
        .generate_invoice(&Invoice::new())
        .await?;

    Ok(())
}
```

A header replaces one of the same name, the ones the client sends by itself (`charset`, `API`) included. A name or a value that HTTP cannot carry fails every request of the copy with `Error::Connection`. The `Debug` output of the client shows the names of the headers, not their values.

To send a header with every request of your application, replace the package's client in `with_services`:

```rust
use laravel::Application;
use netipar_szamlazzhu::{Szamlazzhu, SzamlazzhuConfig, SzamlazzhuServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .with_services(|services| {
        services.singleton(async |app| {
            let config = app.config().section::<SzamlazzhuConfig>();

            Ok(Szamlazzhu::new(config).with_header("X-Partner", "acme"))
        });
    })
    .create();
# let _ = app;
```

## A certificate file of your own

`SZAMLAZZHU_CERT_PATH` names a PEM file of certificate authorities:

```env
SZAMLAZZHU_CERT_PATH=/etc/ssl/szamlazzhu/cacert.pem
```

The client then trusts only the authorities of the file when it connects to szamlazz.hu, in place of the built-in ones. The file is read once, when the client is built.

When the file cannot be read, or it holds no certificate, every request fails with `Error::Certificate`, which holds the path of the file, before anything is sent.

## Logging

The client writes to your application's [log](https://laravel.com/rust/docs/logging) under the `netipar_szamlazzhu` target:

| Level | What it logs |
| --- | --- |
| `debug` | Each request, with the name of its form field and the number of its attachments. |
| `debug` | Each time the session id is kept, and each stored file with its path. |
| `warn` | An invoice szamlazz.hu created but could not email to the buyer, with its number. |
| `warn` | A session id that could not be read from the cache or written to it, with the reason. |
| `error` | A file that could not be stored, with its path and the reason. |

The API key, the session id, the request documents and the answers never reach the log.

The `debug` lines stay quiet under the default `info` level. To see them, raise the target's level:

```ini
LOG_LEVEL=info,netipar_szamlazzhu=debug
```

The HTTP client logs every outgoing request too, with its status and its duration, under the `laravel::http::client` target.
