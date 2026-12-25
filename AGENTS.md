# Szamlazz.hu for Laravel Rust

This repository is a Laravel Rust package: a library crate that integrates with an application through a service provider. It is the Rust port of the Laravel PHP package [`netipar/szamlazzhu`](https://github.com/NETipar/szamlazzhu). Keep the package focused, idiomatic, and easy for Laravel Rust developers to install, test, and maintain.

## Package Conventions

- Use the framework's native package APIs (`ServiceProvider`, `Registrar`, derived `Section` config) before adding abstractions. The package does not depend on third-party package helpers.
- Keep `laravel-rust` default features disabled, so the package never forces Inertia or MiniJinja on an application. Put test-only framework features under `[dev-dependencies]`.
- Require `laravel-rust` with a caret version, never an exact pin: an exact pin conflicts with the version an application chose.
- The crate's minor version follows the framework's. Until 1.0 Cargo treats a new `laravel-rust` minor (0.2, 0.3) as incompatible, so an application on it gets two copies of the framework with a package that requires the older one, and the provider no longer registers. Raise the requirement and the crate's minor version together, and name the framework version in the README's Installation section.
- Keep the crate name (`netipar-szamlazzhu`), the import name (`netipar_szamlazzhu`), Cargo metadata, documentation, and examples aligned.
- Keep tests focused on observable package behavior through the public API: provider wiring, configuration, routes, and documentation promises.
- The examples in `README.md` and in the Markdown guides under `docs/` run as doctests (`build.rs` hands the guides to rustdoc). Hide setup on `# ` lines, and assert what the example promises. Never indent a code block with four spaces in a guide: rustdoc would run it as Rust.
- Consumer documentation is bilingual: keep `docs/en/` and `docs/hu/` in sync with each other and with the README. A Hungarian guide has the same code blocks as its English pair, with English code comments; only the prose is translated. The README's Documentation table lists every guide in both languages. `tests/guides.rs` checks both.

## Port Rules

- The PHP package is the reference for behavior and for the wire format. It ports the official szamlazz.hu PHP SDK; this port follows the PHP package at SDK version 2.12.7.
- The szamlazz.hu XSDs mandate the XML element order: write a request's elements in the order the PHP package's `toXmlArray()` methods and the settings builders in its `Client` emit them.
- Every request is checked against the XML the PHP package sends. A fixture under `tests/fixtures/requests/` is the request the PHP package builds for one document, and the test of the same name sends the same document through the client. The comparison ignores indentation and the PHP package's CDATA sections, nothing else.
- This repository holds no PHP. The fixtures are made in a checkout of the PHP package by its workbench command, `vendor/bin/testbench szamlazzhu:export-request-xml <this repository>/tests/fixtures/requests` (then `composer dump-autoload` there), and only the XML comes here. When a request has no reference document yet, add one to that command first, in the PHP package's own terms: it is a general tool there, not this port's. Never write or edit a fixture by hand.
- The fixtures are validated against the XSDs szamlazz.hu publishes by `tests/fixtures/validate.sh`, which CI runs. Make a fixture a complete document where it can be, so it validates. Where the SDK and the published XSD disagree, follow the PHP package, and name the fixture in the script's `skipped` list with the reason.
- Public API names are English (`payment_method()`), the emitted XML elements keep the Hungarian schema names (`fizmod`). Error messages mirror the SDK's Hungarian messages.
- Documents and their parts are builders: private fields, a `new()`, and consuming setters named after the field. An invoice's header fields live on `Invoice` itself, and `InvoiceKind` replaces the PHP package's invoice subclasses.
- Keep the `SZAMLAZZHU_*` environment variable names of the PHP package, so an existing `.env` keeps working.
- The package only targets Laravel Rust: requests go through the framework's HTTP client, so `client::fake()` intercepts them in tests.
- The session id is kept in the framework's cache, or nowhere with the `null` driver. Do not port the PHP package's `file` and `database` session drivers or its migration: the framework's cache already has database and Redis stores. The environment reads `null` as no value, so the `null` driver is set as `none`.
- A cache that fails never fails a request, neither when the session id is read nor when it is written: the client logs a warning. Once szamlazz.hu has answered, the document exists, and an error would hide its number. `Error::SessionStore` is deprecated and never returned.
- Only an answer that is recognizably the Számla Agent's is a success: one with a `szlahu_*` header, a `sikeres` element, or a `szamla` document. Anything else, such as the error page of a proxy, is `Error::InvalidResponse`.
- An invoice's details come from the `szlahu_*` response headers in both response types, as in the PHP package; an XML response only differs in holding the PDF as base64 text. A receipt request and the taxpayer query are answered with an XML document that carries the details and the errors itself.
- The Számla Agent tells the refusal of an invoice request in the `szlahu_error*` headers, or in an `xmlszamlavalasz` body alone (`sikeres` false, with `hibakod` and `hibauzenet`), as it does when a query fails. Read both: an answer that only checks the headers takes a failed query for a success.
- The agent XSD requires the `elado` element, and the Számla Agent refuses an invoice without it, so an invoice without a seller sends it empty.
- The PHP package asks for a receipt under two names, `getReceiptData()` and `getReceiptPdf()`, which send the same request; the port has `receipt_data()` alone.
- The stored PDFs and answers go to a disk of the framework's storage. A file that cannot be stored never fails the request: the document exists at szamlazz.hu by then, so the client logs the failure and the answer's `stored_pdf()` is `None`. A stored answer never holds the `Set-Cookie` headers, which carry the session id.
- Do not port `SZAMLAZZHU_SAVE_REQUEST_XML`: a request holds the API key, and the PHP package's setting does nothing either. Do not port `SZAMLAZZHU_LOG_CHANNEL`: the framework routes log lines by target and level.
- The client logs through `tracing` under the crate's own target. Never log the API key, the session id, a request document or an answer's body.
- An attachment is the framework's `client::Attachment`, sent as `attachfile1` to `attachfile5` with `generate_invoice` alone.
- `Szamlazzhu::new` stays infallible, so `services.instance(Szamlazzhu::new(config))` keeps its type. What can go wrong with the settings at that point, such as an unreadable certificate file, fails every request instead. The injected client is shared, so a method that changes it, such as `with_header`, returns a copy.
- The certificate file takes the place of the built-in authorities, as a CA bundle does in the PHP package.
- Amounts are `laravel::numeric::Decimal` and dates are `laravel::time::civil::Date`, the framework's own types. Do not port the PHP package's floats and date strings. Amounts are sent as plain digits without trailing zeros, as the PHP package's floats are.
- Do not port the APIs the PHP package's README lists as deprecated.

## Quick Commands

- Formatting check: `cargo fmt --all -- --check`
- Lints: `cargo clippy --locked --all-targets -- -D warnings`
- Tests: `cargo test --locked --all-targets`
- Doctests: `cargo test --locked --doc`
- Documentation: `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps`
- Package contents: `cargo package --locked --list`; build from the packaged files alone: `cargo package --locked`
- Live smoke test (ignored by default; needs the network and the Számla Agent key of a szamlazz.hu account, a test account by preference): `SZAMLAZZHU_API_KEY=... cargo test --test live -- --ignored --test-threads=1`

## Architecture

- `src/provider.rs`: `SzamlazzhuServiceProvider` discovers the package's config sections and registers the `Szamlazzhu` singleton.
- `src/config.rs`: `SzamlazzhuConfig`, a derived `Section` read from the environment; an application overrides fields in `with_config`.
- `src/szamlazzhu.rs`: `Szamlazzhu`, the client handlers receive as `Inject<Szamlazzhu>`. It posts a request document as a multipart file through the framework's HTTP client, with the invoice's attachments and the application's own headers, and trusts the certificate file of the settings.
- `src/session.rs`: the szamlazz.hu session id (`JSESSIONID`), kept in the cache under the SHA-256 hash of the API key.
- `src/store.rs`: the files the client keeps on a storage disk: the PDFs of the documents, and the answers of the Számla Agent.
- `src/response.rs`: `InvoiceResponse`, `InvoiceData`, `ReceiptResponse` and `TaxpayerResponse`, read from the Számla Agent's answer.
- `src/invoice.rs`, `src/seller.rs`, `src/buyer.rs`, `src/item.rs`, `src/waybill.rs`: the invoice and its parts. Each type writes its own XML element in `write_xml`, next to its fields.
- `src/reverse_invoice.rs`, `src/payment.rs`, `src/lookup.rs`: the reverse invoice, the payments of an invoice, and what identifies an invoice, a proforma invoice or a receipt in a query.
- `src/receipt.rs`, `src/receipt_item.rs`: the receipt with its items and payments, the reverse receipt, and the email a receipt is sent in.
- `src/enums.rs`: the fixed value lists (`Currency`, `Language`, `PaymentMethod`, `VatRate`, `InvoiceTemplate`); `Display` gives the text szamlazz.hu receives.
- `src/request.rs`: the request documents, each with the form field the Számla Agent reads it from.
- `src/xml.rs`: the XML writer. `src/error.rs`: `Error`, with the SDK's Hungarian messages.
- `tests/fixtures/requests/`: the request XML of the PHP package, one file per document; `tests/fixtures/validate.sh` checks them against the published XSDs.
- `tests/common/mod.rs`: the host application, the fake answers of szamlazz.hu, and the fixture comparison. The application stores no PDF, so only the tests that fake a disk write files.
- `tests/invoice_request.rs`, `tests/invoice_response.rs`, `tests/session.rs`: the client through `client::fake()`: what it sends, what it makes of the answer, and how it keeps the session.
- `tests/reverse_invoice.rs`, `tests/invoice_payment.rs`, `tests/proforma_deletion.rs`, `tests/invoice_query.rs`: the other invoice requests, each with its fixtures and its answers.
- `tests/receipt.rs`, `tests/taxpayer.rs`: the receipt requests and the taxpayer query, with their fixtures and their answers.
- `tests/storage.rs`, `tests/attachments.rs`, `tests/custom_headers.rs`, `tests/certificate.rs`, `tests/logging.rs`: the stored files on a faked disk, the attached files, the application's headers, the certificate file, and what the client logs.
- `tests/provider.rs`: a host application built with `for_testing`, exercising the provider through a routed request.
- `tests/guides.rs`: the guides under `docs/`: the README lists each in both languages, and a Hungarian guide holds the code of its English pair.
- `tests/live.rs`: the only tests that leave the machine. They call the real szamlazz.hu with the Számla Agent key of the environment, and only send requests that issue no document: a taxpayer query, queries for an invoice that does not exist, and an invoice preview (`elonezetpdf`, for which the published schema says that no document is created). They check that szamlazz.hu accepts the package's requests and answers in the shape the package reads. Run them before a release and when a request document or an answer type changes. Never add a test there that creates, reverses, pays, deletes or emails a document.
- `docs/en/`, `docs/hu/`: the guides, in English and in Hungarian.

## Release

- Never tag, publish, or create a GitHub release autonomously: each of them needs the maintainer's explicit approval.
- A release is a GitHub release tagged `v<version>`, where `<version>` is the `version` of `Cargo.toml` (and of `Cargo.lock`), raised in a pull request before the release. Until 1.0 a breaking change raises the minor version.
- Write the release's description by hand, for the crate's users, under the headings of `CHANGELOG.md` (`### Added`, `### Changed`, `### Fixed`, `### Documentation`): the changelog workflow copies it into the changelog as it is. GitHub's generated notes only list pull request titles; `.github/release.yml` groups them by label (`breaking`, `enhancement`, `bug`, `documentation`, `dependencies`, `maintenance`; `skip-changelog` leaves one out), which helps to collect what changed.
- `.github/workflows/publish.yml` runs when the release is published: it checks that the tag is the crate's version, then publishes to crates.io with Trusted Publishing (no stored token), in the `release` environment. It skips a version that is already on crates.io.
- The crate's settings on crates.io name the trusted publisher: owner `NETipar`, repository `szamlazzhu-rust`, workflow `publish.yml`, environment `release`. Renaming the workflow file or the environment stops publishing until those settings follow. `0.1.0` was published by hand, because crates.io lets a workflow publish only a crate that already exists.
- `.github/workflows/update-changelog.yml` then writes the release's description into `CHANGELOG.md` on `main` and moves the `Unreleased` compare link. Don't edit released sections by hand.
- Before a release: update the lockfile (`cargo update`), because an application that installs the crate resolves the newest compatible dependencies, not the crate's lockfile; then run the full validation of Quick Commands, the package build, and the live smoke test. The README's opening note says which requests have run against the real szamlazz.hu: keep it true to what the live smoke test covers.
