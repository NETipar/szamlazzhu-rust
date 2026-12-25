# A kapcsolat

A kliens a keretrendszer [HTTP-kliensén](https://laravel.com/rust/docs/http-client) keresztül beszél a szamlazz.hu-val. Ez az útmutató arról szól, mit küld a kérésen felül, és mit ír a naplóba.

## Időkorlátok

A `SZAMLAZZHU_TIMEOUT` azt adja meg, hány másodpercig vár a kliens a válaszra; az alapérték `30`. A `SZAMLAZZHU_CONNECT_TIMEOUT` azt, hogy hány másodpercig vár a kapcsolat felépülésére; a `0`, az alapérték, a HTTP-kliens saját korlátját hagyja érvényben.

Az időtúllépésre futó kérés `Error::Connection` hibával áll meg. A szamlazz.hu ettől még megkaphatta: lásd [Kérés, amely talán megérkezett](valaszok-es-hibak.md#kérés-amely-talán-megérkezett).

## A munkamenet

A szamlazz.hu a kérésre munkamenet-sütivel válaszol, és az a kérés, amely visszaküldi a sütit, nem jelentkezik be újra. A kliens a munkamenet-azonosítót egy órán át az alkalmazás [cache-ében](https://laravel.com/rust/docs/cache) tartja, olyan kulcs alatt, amely az API-kulcs SHA-256 hash-ét tartalmazza, magát a kulcsot soha.

- `SZAMLAZZHU_SESSION_DRIVER`: `cache`, vagy `none`, ha minden kérés új munkamenetet kezdjen.
- `SZAMLAZZHU_SESSION_CACHE_STORE`: a munkamenet-azonosítót őrző cache store. Nélküle az alapértelmezett store őrzi.
- `session_cache_prefix`, `session_ttl`: a cache-kulcs előtagja és a munkamenet-azonosító élettartama; a [`with_config`-ban](konfiguracio.md#beállítások-felülírása-kódból) állíthatók.

Ha a munkamenet-azonosítót nem lehet kiolvasni vagy beírni, a kérés ettől nem bukik el: a kliens figyelmeztetést naplóz, a szamlazz.hu pedig új munkamenetet kezd. Mire a szamlazz.hu válaszol, a bizonylat már létezik, ezért a számát akkor is megkapod, ha a cache hibázik.

## Egyedi fejlécek

A `with_header` a kliens egy másolatát adja, amely minden kéréssel elküld egy saját fejlécet. A kliens, amelyen a handlereid osztoznak, változatlan marad:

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

A fejléc felülírja az azonos nevűt, azokat is, amelyeket a kliens magától küld (`charset`, `API`). Az olyan név vagy érték, amelyet a HTTP nem tud hordozni, a másolat minden kérését `Error::Connection` hibával buktatja el. A kliens `Debug` kimenete a fejlécek nevét mutatja, az értéküket nem.

Ha az alkalmazásod minden kérésével szeretnél elküldeni egy fejlécet, cseréld le a csomag kliensét a `with_services`-ben:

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

## Saját tanúsítványfájl

A `SZAMLAZZHU_CERT_PATH` egy hitelesítésszolgáltatókat tartalmazó PEM-fájlt nevez meg:

```env
SZAMLAZZHU_CERT_PATH=/etc/ssl/szamlazzhu/cacert.pem
```

A kliens ekkor a szamlazz.hu-hoz kapcsolódva csak a fájl hitelesítésszolgáltatóiban bízik meg, a beépítettek helyett. A fájlt egyszer olvassa be, a kliens felépítésekor.

Ha a fájl nem olvasható, vagy nincs benne tanúsítvány, minden kérés `Error::Certificate` hibával áll meg, mielőtt bármi elmenne; a hiba a fájl útvonalát is tartalmazza.

## Naplózás

A kliens az alkalmazásod [naplójába](https://laravel.com/rust/docs/logging) ír, a `netipar_szamlazzhu` cél alatt:

| Szint | Mit naplóz |
| --- | --- |
| `debug` | Minden kérést, az űrlapmezője nevével és a csatolmányai számával. |
| `debug` | Azt, hogy eltette a munkamenet-azonosítót, és minden mentett fájlt az útvonalával. |
| `warn` | Azt a számlát, amelyet a szamlazz.hu elkészített, de nem tudott e-mailben elküldeni a vevőnek, a számával. |
| `warn` | Azt, hogy a munkamenet-azonosítót nem lehetett a cache-ből kiolvasni vagy oda beírni, az okával. |
| `error` | Azt a fájlt, amelyet nem lehetett eltárolni, az útvonalával és az okával. |

Az API-kulcs, a munkamenet-azonosító, a kérésdokumentumok és a válaszok soha nem kerülnek a naplóba.

A `debug` sorok az alapértelmezett `info` szinten nem látszanak. Ha látni szeretnéd őket, emeld meg a cél szintjét:

```ini
LOG_LEVEL=info,netipar_szamlazzhu=debug
```

A HTTP-kliens is naplóz minden kimenő kérést, az állapotkódjával és az időtartamával, a `laravel::http::client` cél alatt.
