use crate::xml::XmlWriter;

/// The seller's details that a document overrides: the bank account and the notification email.
///
/// The seller itself is the szamlazz.hu account the API key belongs to.
#[derive(Debug, Clone, Default)]
pub struct Seller {
    bank_name: Option<String>,
    bank_account_number: Option<String>,
    email_reply_to: Option<String>,
    email_subject: Option<String>,
    email_content: Option<String>,
    signatory_name: Option<String>,
}

impl Seller {
    /// A seller without any override.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The name of the seller's bank.
    #[must_use]
    pub fn bank_name(mut self, bank_name: impl Into<String>) -> Self {
        self.bank_name = Some(bank_name.into());
        self
    }

    /// The seller's bank account number.
    #[must_use]
    pub fn bank_account_number(mut self, bank_account_number: impl Into<String>) -> Self {
        self.bank_account_number = Some(bank_account_number.into());
        self
    }

    /// The reply-to address of the notification email.
    #[must_use]
    pub fn email_reply_to(mut self, email_reply_to: impl Into<String>) -> Self {
        self.email_reply_to = Some(email_reply_to.into());
        self
    }

    /// The subject of the notification email.
    #[must_use]
    pub fn email_subject(mut self, email_subject: impl Into<String>) -> Self {
        self.email_subject = Some(email_subject.into());
        self
    }

    /// The text of the notification email.
    #[must_use]
    pub fn email_content(mut self, email_content: impl Into<String>) -> Self {
        self.email_content = Some(email_content.into());
        self
    }

    /// The name of the person who signs the document for the seller.
    #[must_use]
    pub fn signatory_name(mut self, signatory_name: impl Into<String>) -> Self {
        self.signatory_name = Some(signatory_name.into());
        self
    }

    /// Writes the `elado` element.
    pub(crate) fn write_xml(&self, xml: &mut XmlWriter) {
        xml.element("elado", |xml| {
            xml.optional("bank", self.bank_name.as_deref());
            xml.optional("bankszamlaszam", self.bank_account_number.as_deref());
            xml.optional("emailReplyto", self.email_reply_to.as_deref());
            xml.optional("emailTargy", self.email_subject.as_deref());
            xml.optional("emailSzoveg", self.email_content.as_deref());
            xml.optional("alairoNeve", self.signatory_name.as_deref());
        });
    }
}
