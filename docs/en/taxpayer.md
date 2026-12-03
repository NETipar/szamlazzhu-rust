# Querying a taxpayer

`taxpayer` asks the Hungarian tax authority's registry, through szamlazz.hu, about a tax number. Use it to check a buyer's tax number before you issue an invoice.

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::Szamlazzhu;

pub async fn check(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<bool> {
    let taxpayer = szamlazzhu.taxpayer("12345678-1-42").await?;

    Ok(taxpayer.is_valid())
}
```

The first eight characters of a tax number identify the taxpayer, so the client sends those alone: `12345678-1-42` and `12345678` ask the same question.

## The answer

| Method | What it gives |
| --- | --- |
| `is_valid()` | Whether the tax number belongs to a valid taxpayer. |
| `has_data()` | Whether the answer holds the taxpayer's data, such as its name and address. |
| `request_id()` | The identifier of the query at the tax authority. |
| `timestamp()` | When the tax authority answered, as it writes it. |
| `request_version()` | The version of the tax authority's interface. |
| `xml()` | The tax authority's answer as it arrived. |

The package does not read the taxpayer's data into types of its own: `xml()` is the tax authority's document, for the XML reader your application uses. Its elements may carry namespace prefixes, so read them by their local names.

## A refused query

A query the tax authority refuses fails with `Error::TaxpayerQuery`. Its error code is a word, not a number:

```rust
use netipar_szamlazzhu::Error;

let error = Error::TaxpayerQuery {
    code: "INVALID_REQUEST".to_owned(),
    message: "Hibás kérés".to_owned(),
};

assert_eq!(error.to_string(), "Agent hiba: [INVALID_REQUEST], Hibás kérés");
```
