# Release Notes

## [Unreleased](https://github.com/NETipar/szamlazzhu-rust/compare/v0.2.0...HEAD)

## [v0.2.0](https://github.com/NETipar/szamlazzhu-rust/compare/v0.1.0...v0.2.0) - 2026-12-04

### Changed

- The crate requires `laravel-rust` 0.2. An application on `laravel-rust` 0.1 stays on `netipar-szamlazzhu` 0.1: the two minor versions of the framework don't mix in one application.
- A zero amount that is written with two decimals is sent as `0.00` instead of `0`, as the framework's `Decimal` displays it from 0.2 on. It concerns the insured value of an MPL waybill, which the PHP package sends the same way, and a credit note that rounds to zero.

## [v0.1.0](https://github.com/NETipar/szamlazzhu-rust/compare/2a4a7bd11ce6b3abd4a4bb4ba8e70edc8831fdc1...v0.1.0) - 2026-12-03

### Added

- The first release: the Rust port of [`netipar/szamlazzhu`](https://github.com/NETipar/szamlazzhu) for Laravel Rust applications, following the szamlazz.hu Számla Agent SDK 2.12.7.
- `SzamlazzhuServiceProvider` reads the `SZAMLAZZHU_*` environment variables of the PHP package and registers the `Szamlazzhu` client.
- Invoices and the documents created like them: prepayment, final and corrective invoices, proforma invoices and delivery notes, with waybills and attachments.
- Reverse invoices, payments, proforma deletion, and queries for the data and the PDF of an invoice.
- Receipts: create, reverse, email and query; and the taxpayer query.
- Amounts are exact decimals and dates are typed; the errors keep the SDK's Hungarian messages.
- The client stores the PDFs, and on request the answers, on a storage disk; keeps the szamlazz.hu session in the cache; sends custom headers; trusts a certificate file of your own; and logs through `tracing` without the API key.
- Guides in English and in Hungarian.
