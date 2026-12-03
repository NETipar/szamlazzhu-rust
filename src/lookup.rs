use crate::error::Error;

/// What identifies an invoice in a query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvoiceLookup {
    /// The number of the invoice.
    Number(String),
    /// The number of the order the invoice was issued for.
    OrderNumber(String),
    /// The identifier the invoice was given by the system that asked for it.
    ExternalId(String),
}

impl InvoiceLookup {
    /// The invoice with the given number.
    #[must_use]
    pub fn number(number: impl Into<String>) -> Self {
        Self::Number(number.into())
    }

    /// The invoice of the order with the given number.
    #[must_use]
    pub fn order_number(order_number: impl Into<String>) -> Self {
        Self::OrderNumber(order_number.into())
    }

    /// The invoice with the given external identifier.
    #[must_use]
    pub fn external_id(external_id: impl Into<String>) -> Self {
        Self::ExternalId(external_id.into())
    }

    /// The `szamlaszam`, `rendelesSzam` and `szamlaKulsoAzon` values of a query. The first two
    /// are always sent, empty when the lookup is by something else.
    pub(crate) fn parts(&self) -> Result<(&str, &str, Option<&str>), Error> {
        match self {
            Self::Number(number) => Ok((number, "", None)),
            Self::OrderNumber(order_number) => Ok(("", order_number, None)),
            Self::ExternalId(external_id) if external_id.trim().is_empty() => {
                Err(Error::ExternalIdEmpty)
            }
            Self::ExternalId(external_id) => Ok(("", "", Some(external_id))),
        }
    }
}

/// What identifies a proforma invoice to delete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProformaLookup {
    /// The number of the proforma invoice.
    Number(String),
    /// The number of the order the proforma invoice was issued for.
    OrderNumber(String),
}

impl ProformaLookup {
    /// The proforma invoice with the given number.
    #[must_use]
    pub fn number(number: impl Into<String>) -> Self {
        Self::Number(number.into())
    }

    /// The proforma invoice of the order with the given number.
    #[must_use]
    pub fn order_number(order_number: impl Into<String>) -> Self {
        Self::OrderNumber(order_number.into())
    }
}

/// What identifies a receipt in a query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReceiptLookup {
    /// The number of the receipt.
    Number(String),
    /// The number of the order the receipt was issued for.
    OrderNumber(String),
}

impl ReceiptLookup {
    /// The receipt with the given number.
    #[must_use]
    pub fn number(number: impl Into<String>) -> Self {
        Self::Number(number.into())
    }

    /// The receipt of the order with the given number.
    #[must_use]
    pub fn order_number(order_number: impl Into<String>) -> Self {
        Self::OrderNumber(order_number.into())
    }
}
