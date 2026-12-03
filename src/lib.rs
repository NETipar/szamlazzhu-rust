#![doc = include_str!("../README.md")]

mod buyer;
mod config;
mod enums;
mod error;
mod invoice;
mod item;
mod lookup;
mod payment;
mod provider;
mod receipt;
mod receipt_item;
mod request;
mod response;
mod reverse_invoice;
mod seller;
mod session;
mod store;
mod szamlazzhu;
mod waybill;
mod xml;

pub use buyer::{Buyer, BuyerLedger};
pub use config::{ResponseType, SessionDriver, SzamlazzhuConfig};
pub use enums::{Currency, InvoiceTemplate, Language, PaymentMethod, VatRate};
pub use error::Error;
pub use invoice::{Invoice, InvoiceKind};
pub use item::{InvoiceItem, InvoiceItemLedger};
pub use lookup::{InvoiceLookup, ProformaLookup, ReceiptLookup};
pub use payment::{InvoiceCreditNote, InvoicePayment};
pub use provider::SzamlazzhuServiceProvider;
pub use receipt::{Receipt, ReceiptCreditNote, ReceiptEmail, ReverseReceipt};
pub use receipt_item::{ReceiptItem, ReceiptItemLedger};
pub use response::{InvoiceData, InvoiceResponse, ReceiptResponse, TaxpayerResponse};
pub use reverse_invoice::ReverseInvoice;
pub use seller::Seller;
pub use szamlazzhu::Szamlazzhu;
pub use waybill::{MplWaybill, PppWaybill, SprinterWaybill, TransoflexWaybill, Waybill};

/// The Markdown guides under `docs/`, compiled as doctests. See `build.rs`.
#[cfg(doctest)]
mod guides {
    include!(concat!(env!("OUT_DIR"), "/guides.rs"));
}
