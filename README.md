# Szamlazz.hu for Laravel Rust

[Szamlazz.hu](https://www.szamlazz.hu) invoicing API integration for [Laravel Rust](https://github.com/laravel/rust) applications. It is the Rust port of [`netipar/szamlazzhu`](https://github.com/NETipar/szamlazzhu), the Laravel PHP package.

> [!WARNING]
> The port is under development. The crate is not on crates.io yet, and this version only wires the package into an application: it registers the configuration and the client, without any API call.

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
