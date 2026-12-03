#![doc = include_str!("../README.md")]

mod buyer;
mod config;
mod enums;
mod error;
mod invoice;
mod item;
mod provider;
mod request;
mod response;
mod seller;
mod session;
mod szamlazzhu;
mod waybill;
mod xml;

pub use buyer::{Buyer, BuyerLedger};
pub use config::{ResponseType, SessionDriver, SzamlazzhuConfig};
pub use enums::{Currency, InvoiceTemplate, Language, PaymentMethod, VatRate};
pub use error::Error;
pub use invoice::{Invoice, InvoiceKind};
pub use item::{InvoiceItem, InvoiceItemLedger};
pub use provider::SzamlazzhuServiceProvider;
pub use response::InvoiceResponse;
pub use seller::Seller;
pub use szamlazzhu::Szamlazzhu;
pub use waybill::{MplWaybill, PppWaybill, SprinterWaybill, TransoflexWaybill, Waybill};

/// The Markdown guides under `docs/`, compiled as doctests. See `build.rs`.
#[cfg(doctest)]
mod guides {
    include!(concat!(env!("OUT_DIR"), "/guides.rs"));
}
