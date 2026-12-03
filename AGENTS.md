# Szamlazz.hu for Laravel Rust

This repository is a Laravel Rust package: a library crate that integrates with an application through a service provider. It is the Rust port of the Laravel PHP package [`netipar/szamlazzhu`](https://github.com/NETipar/szamlazzhu). Keep the package focused, idiomatic, and easy for Laravel Rust developers to install, test, and maintain.

## Package Conventions

- Use the framework's native package APIs (`ServiceProvider`, `Registrar`, derived `Section` config) before adding abstractions. The package does not depend on third-party package helpers.
- Keep `laravel-rust` default features disabled, so the package never forces Inertia or MiniJinja on an application. Put test-only framework features under `[dev-dependencies]`.
- Require `laravel-rust` with a caret version, never an exact pin: an exact pin conflicts with the version an application chose.
- Keep the crate name (`netipar-szamlazzhu`), the import name (`netipar_szamlazzhu`), Cargo metadata, documentation, and examples aligned.
- Keep tests focused on observable package behavior through the public API: provider wiring, configuration, routes, and documentation promises.
- The examples in `README.md` and in the Markdown guides under `docs/` run as doctests (`build.rs` hands the guides to rustdoc). Hide setup on `# ` lines, and assert what the example promises.

## Port Rules

- The PHP package is the reference for behavior and for the wire format. It ports the official szamlazz.hu PHP SDK; this port follows the PHP package at SDK version 2.12.7.
- The szamlazz.hu XSDs mandate the XML element order: write a request's elements in the order the PHP package's `toXmlArray()` methods and the settings builders in its `Client` emit them. When porting a request, take the expected XML from the PHP package's tests; its `tests/Feature/RequestWireFormatTest.php` guards the settings order.
- Public API names are English (`set_payment_method()`), the emitted XML elements keep the Hungarian schema names (`fizmod`). Error messages mirror the SDK's Hungarian messages.
- Keep the `SZAMLAZZHU_*` environment variable names of the PHP package, so an existing `.env` keeps working.
- The package only targets Laravel Rust: requests go through the framework's HTTP client, so `client::fake()` intercepts them in tests.
- Session ids are kept behind a `SessionStore` trait with `cache` and `null` stores only. Do not port the PHP package's `file` and `database` session drivers or its migration: the framework's cache already has database and Redis stores.
- Amounts are `rust_decimal::Decimal` and dates are `jiff` types. Do not port the PHP package's floats and date strings.
- Do not port the APIs the PHP package's README lists as deprecated.

## Quick Commands

- Formatting check: `cargo fmt --all -- --check`
- Lints: `cargo clippy --locked --all-targets -- -D warnings`
- Tests: `cargo test --locked --all-targets`
- Doctests: `cargo test --locked --doc`
- Documentation: `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps`
- Package contents: `cargo package --locked --list`

## Architecture

- `src/provider.rs`: `SzamlazzhuServiceProvider` discovers the package's config sections and registers the `Szamlazzhu` singleton.
- `src/config.rs`: `SzamlazzhuConfig`, a derived `Section` read from the environment; an application overrides fields in `with_config`.
- `src/szamlazzhu.rs`: `Szamlazzhu`, the client handlers receive as `Inject<Szamlazzhu>`.
- `tests/provider.rs`: a host application built with `for_testing`, exercising the provider through a routed request.

## Release

- `publish = false` stays in `Cargo.toml` until the first release is explicitly authorized. Never publish autonomously.
