#![doc = include_str!("../README.md")]

mod buyer;
mod config;
mod enums;
mod error;
mod invoice;
mod item;
mod provider;
// The client sends the requests from the next step of the port; until then only tests build them.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the client does not send the requests yet")
)]
mod request;
mod seller;
mod szamlazzhu;
mod waybill;
mod xml;

pub use buyer::{Buyer, BuyerLedger};
pub use config::SzamlazzhuConfig;
pub use enums::{Currency, InvoiceTemplate, Language, PaymentMethod, VatRate};
pub use invoice::{Invoice, InvoiceKind};
pub use item::{InvoiceItem, InvoiceItemLedger};
pub use provider::SzamlazzhuServiceProvider;
pub use seller::Seller;
pub use szamlazzhu::Szamlazzhu;
pub use waybill::{MplWaybill, PppWaybill, SprinterWaybill, TransoflexWaybill, Waybill};

/// The Markdown guides under `docs/`, compiled as doctests. See `build.rs`.
#[cfg(doctest)]
mod guides {
    include!(concat!(env!("OUT_DIR"), "/guides.rs"));
}
