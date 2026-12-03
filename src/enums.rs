//! The fixed value lists of the Számla Agent API.

use std::fmt;

use laravel::numeric::Decimal;

/// Declares an enum whose variants are each sent as a fixed text.
macro_rules! wire_enum {
    (
        $(#[$attribute:meta])*
        $name:ident {
            $($variant:ident => $value:literal),+ $(,)?
        }
    ) => {
        $(#[$attribute])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $(
                #[doc = concat!("Sent as `", $value, "`.")]
                $variant,
            )+
        }

        impl $name {
            /// The text szamlazz.hu receives for this value.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $value,)+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(self.as_str())
            }
        }
    };
}

wire_enum! {
    /// The currency of a document.
    Currency {
        Ft => "Ft",
        Huf => "HUF",
        Eur => "EUR",
        Chf => "CHF",
        Usd => "USD",
        Aed => "AED",
        Aud => "AUD",
        Bgn => "BGN",
        Brl => "BRL",
        Cad => "CAD",
        Cny => "CNY",
        Czk => "CZK",
        Dkk => "DKK",
        Eek => "EEK",
        Gbp => "GBP",
        Hkd => "HKD",
        Hrk => "HRK",
        Idr => "IDR",
        Ils => "ILS",
        Inr => "INR",
        Isk => "ISK",
        Jpy => "JPY",
        Krw => "KRW",
        Ltl => "LTL",
        Lvl => "LVL",
        Mxn => "MXN",
        Myr => "MYR",
        Nok => "NOK",
        Nzd => "NZD",
        Php => "PHP",
        Pln => "PLN",
        Ron => "RON",
        Rsd => "RSD",
        Rub => "RUB",
        Sek => "SEK",
        Sgd => "SGD",
        Thb => "THB",
        Try => "TRY",
        Uah => "UAH",
        Vnd => "VND",
        Zar => "ZAR",
    }
}

wire_enum! {
    /// The language a document is issued in.
    Language {
        Hungarian => "hu",
        English => "en",
        German => "de",
        Italian => "it",
        Romanian => "ro",
        Slovak => "sk",
        Croatian => "hr",
        French => "fr",
        Spanish => "es",
        Czech => "cz",
        Polish => "pl",
        Bulgarian => "bg",
        Dutch => "nl",
        Russian => "ru",
        Slovenian => "si",
    }
}

wire_enum! {
    /// The layout of the invoice image.
    InvoiceTemplate {
        Default => "SzlaMost",
        Traditional => "SzlaNoEnv",
        EnvFriendly => "SzlaAlap",
        Thermal8cm => "Szla8cm",
        Retro => "SzlaTomb",
    }
}

/// How a document is paid.
///
/// szamlazz.hu prints the text on the document as it is, so [`PaymentMethod::Custom`] carries
/// any method the list does not name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PaymentMethod {
    /// Sent as `átutalás`.
    BankTransfer,
    /// Sent as `készpénz`.
    Cash,
    /// Sent as `bankkártya`.
    CreditCard,
    /// Sent as `csekk`.
    Check,
    /// Sent as `utánvét`.
    CashOnDelivery,
    /// Sent as `PayPal`.
    PayPal,
    /// Sent as `SZÉP kártya`.
    Szep,
    /// Sent as `OTP Simple`.
    Otp,
    /// Sent as `kompenzáció`.
    Compensation,
    /// Sent as `utalvány`.
    Voucher,
    /// Sent as `Barion`.
    Barion,
    /// Sent as `egyéb`.
    Other,
    /// Sent as the text it holds.
    Custom(String),
}

impl PaymentMethod {
    /// The text szamlazz.hu receives for this value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::BankTransfer => "átutalás",
            Self::Cash => "készpénz",
            Self::CreditCard => "bankkártya",
            Self::Check => "csekk",
            Self::CashOnDelivery => "utánvét",
            Self::PayPal => "PayPal",
            Self::Szep => "SZÉP kártya",
            Self::Otp => "OTP Simple",
            Self::Compensation => "kompenzáció",
            Self::Voucher => "utalvány",
            Self::Barion => "Barion",
            Self::Other => "egyéb",
            Self::Custom(method) => method,
        }
    }
}

impl fmt::Display for PaymentMethod {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// The VAT rate of an item: a percentage, or one of the codes szamlazz.hu names.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum VatRate {
    /// A percentage, sent as the number; build it with [`VatRate::percent`].
    Percent(Decimal),
    /// Sent as `TAM`.
    Tam,
    /// Sent as `AAM`.
    Aam,
    /// Sent as `EU`.
    Eu,
    /// Sent as `EUK`.
    Euk,
    /// Sent as `MAA`.
    Maa,
    /// Sent as `F.AFA`.
    FAfa,
    /// Sent as `K.AFA`.
    KAfa,
    /// Sent as `ÁKK`.
    Akk,
    /// Sent as `TAHK`.
    Tahk,
    /// Sent as `EUT`.
    Eut,
    /// Sent as `EUKT`.
    Eukt,
    /// Sent as `KBAET`.
    Kbaet,
    /// Sent as `KBAUK`.
    Kbauk,
    /// Sent as `EAM`.
    Eam,
    /// Sent as `ATK`.
    Atk,
    /// Sent as `EUFAD37`.
    Eufad37,
    /// Sent as `EUFADE`.
    Eufade,
    /// Sent as `EUE`.
    Eue,
    /// Sent as `HO`.
    Ho,
}

impl VatRate {
    /// A percentage rate, such as `VatRate::percent(27)`.
    #[must_use]
    pub fn percent(rate: impl Into<Decimal>) -> Self {
        Self::Percent(rate.into())
    }
}

impl fmt::Display for VatRate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = match self {
            Self::Percent(rate) => return rate.normalized().fmt(formatter),
            Self::Tam => "TAM",
            Self::Aam => "AAM",
            Self::Eu => "EU",
            Self::Euk => "EUK",
            Self::Maa => "MAA",
            Self::FAfa => "F.AFA",
            Self::KAfa => "K.AFA",
            Self::Akk => "ÁKK",
            Self::Tahk => "TAHK",
            Self::Eut => "EUT",
            Self::Eukt => "EUKT",
            Self::Kbaet => "KBAET",
            Self::Kbauk => "KBAUK",
            Self::Eam => "EAM",
            Self::Atk => "ATK",
            Self::Eufad37 => "EUFAD37",
            Self::Eufade => "EUFADE",
            Self::Eue => "EUE",
            Self::Ho => "HO",
        };

        formatter.write_str(code)
    }
}
