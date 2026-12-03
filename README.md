# Szamlazz.hu for Laravel Rust

[Szamlazz.hu](https://www.szamlazz.hu) invoicing API integration for [Laravel Rust](https://github.com/laravel/rust) applications. It is the Rust port of [`netipar/szamlazzhu`](https://github.com/NETipar/szamlazzhu), the Laravel PHP package.

> [!WARNING]
> The port is under development. The crate is not on crates.io yet, and this version registers the configuration and the client and builds invoices, without any API call.

## Installation

Requires Rust 1.99+ and `laravel-rust` 0.1.5+. Until the first release, add the crate as a Git dependency:

```toml
[dependencies]
netipar-szamlazzhu = { git = "https://github.com/NETipar/szamlazzhu-rust" }
```

Then register the service provider in your application's `src/app.rs`:

```rust
use laravel::Application;
use netipar_szamlazzhu::SzamlazzhuServiceProvider;

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .create();
# assert_eq!(
#     app.config().section::<netipar_szamlazzhu::SzamlazzhuConfig>().api_url,
#     "https://www.szamlazz.hu/szamla/",
# );
```

## Configuration

The provider reads its settings from the environment:

- `SZAMLAZZHU_API_URL`: the address of the Számla Agent endpoint. Defaults to `https://www.szamlazz.hu/szamla/`.

Your application may override a setting in `with_config`, which runs after the provider has read the environment:

```rust
use laravel::Application;
use netipar_szamlazzhu::{SzamlazzhuConfig, SzamlazzhuServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SzamlazzhuServiceProvider);
    })
    .with_config(|config, _| {
        config.section_mut::<SzamlazzhuConfig>().api_url = "https://agent.example.test/szamla/".to_owned();
    })
    .create();
# assert_eq!(
#     app.config().section::<SzamlazzhuConfig>().api_url,
#     "https://agent.example.test/szamla/",
# );
```

## Usage

Inject the client into a handler:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::Szamlazzhu;

pub async fn endpoint(szamlazzhu: Inject<Szamlazzhu>) -> String {
    szamlazzhu.api_url().to_owned()
}
```

### Building an invoice

Build a document with its fluent setters. Dates are `laravel::time::civil::Date` values and amounts are `laravel::numeric::Decimal` values, so a whole number converts by itself and a fraction parses from text:

```rust
use laravel::numeric::Decimal;
use laravel::time::civil::date;
use netipar_szamlazzhu::{
    Buyer, Currency, Invoice, InvoiceItem, Language, PaymentMethod, Seller, VatRate,
};

let invoice = Invoice::new()
    .issue_date(date(2026, 2, 9))
    .fulfillment_date(date(2026, 2, 9))
    .payment_due(date(2026, 2, 17))
    .payment_method(PaymentMethod::BankTransfer)
    .currency(Currency::Huf)
    .language(Language::Hungarian)
    .seller(
        Seller::new()
            .bank_name("OTP Bank")
            .bank_account_number("11111111-22222222-33333333"),
    )
    .buyer(
        Buyer::new()
            .name("Customer Kft.")
            .zip_code("1234")
            .city("Budapest")
            .address("Main Street 1.")
            .tax_number("12345678-1-42"),
    )
    .item(
        InvoiceItem::new()
            .name("Product name")
            .quantity(2)
            .quantity_unit("db")
            .net_unit_price("9999.5".parse::<Decimal>()?)
            .vat(VatRate::percent(27))
            .net_price(19999)
            .vat_amount("5399.73".parse::<Decimal>()?)
            .gross_amount("25398.73".parse::<Decimal>()?),
    );
# assert_eq!(invoice.kind(), netipar_szamlazzhu::InvoiceKind::Invoice);
# Ok::<_, laravel::Error>(())
```

The other documents szamlazz.hu creates like an invoice start from their own constructor: `Invoice::prepayment()`, `Invoice::final_invoice()`, `Invoice::corrective()`, `Invoice::proforma()` and `Invoice::delivery_note()`.

The client cannot send a document yet.

## Testing

```sh
cargo test --locked --all-targets
cargo test --locked --doc
```

The examples in this README and in the guides under `docs/` run as doctests.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).
