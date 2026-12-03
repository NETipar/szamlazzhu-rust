# Adózó lekérdezése

A `taxpayer` a szamlazz.hu-n keresztül a NAV nyilvántartásától kérdez meg egy adószámot. Így a számla kiállítása előtt ellenőrizheted a vevő adószámát.

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::Szamlazzhu;

pub async fn check(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<bool> {
    let taxpayer = szamlazzhu.taxpayer("12345678-1-42").await?;

    Ok(taxpayer.is_valid())
}
```

Az adózót az adószám első nyolc karaktere azonosítja, ezért a kliens csak ezeket küldi el: a `12345678-1-42` és a `12345678` ugyanazt kérdezi.

## A válasz

| Metódus | Mit ad |
| --- | --- |
| `is_valid()` | Érvényes adózóhoz tartozik-e az adószám. |
| `has_data()` | Tartalmazza-e a válasz az adózó adatait, például a nevét és a címét. |
| `request_id()` | A lekérdezés azonosítója a NAV-nál. |
| `timestamp()` | Mikor válaszolt a NAV, ahogy ő írja. |
| `request_version()` | A NAV interfészének verziója. |
| `xml()` | A NAV válasza úgy, ahogy megérkezett. |

A csomag az adózó adatait nem olvassa be saját típusokba: az `xml()` a NAV dokumentuma, annak az XML-olvasónak, amelyet az alkalmazásod használ. Az elemei névtérelőtagot viselhetnek, ezért a helyi nevük alapján olvasd őket.

## Elutasított lekérdezés

A NAV által elutasított lekérdezés `Error::TaxpayerQuery` hibával áll meg. A hibakódja szó, nem szám:

```rust
use netipar_szamlazzhu::Error;

let error = Error::TaxpayerQuery {
    code: "INVALID_REQUEST".to_owned(),
    message: "Hibás kérés".to_owned(),
};

assert_eq!(error.to_string(), "Agent hiba: [INVALID_REQUEST], Hibás kérés");
```
