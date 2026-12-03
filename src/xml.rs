//! A minimal writer for the request documents the Számla Agent accepts.

use std::fmt::Display;

use laravel::numeric::Decimal;

use crate::error::Error;

const BASE_URL: &str = "http://www.szamlazz.hu/";
const INDENT: &str = "  ";

/// Writes an XML document element by element, in the order of the calls.
///
/// The szamlazz.hu XSDs fix the element order, so the order of the calls is part of the wire
/// format.
#[derive(Debug)]
pub(crate) struct XmlWriter {
    out: String,
    depth: usize,
    /// The first element whose value held a character XML 1.0 forbids.
    invalid: Option<String>,
}

/// Builds the document of `schema`, whose XSD szamlazz.hu publishes under `xsd_directory`.
pub(crate) fn document(
    schema: &str,
    xsd_directory: &str,
    children: impl FnOnce(&mut XmlWriter),
) -> Result<String, Error> {
    // The namespace and the schema location differ by the `szamla/` segment, as in the SDK.
    let root = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <{schema} xmlns=\"{BASE_URL}{schema}\" \
         xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" \
         xsi:schemaLocation=\"{BASE_URL}szamla/{schema} \
         {BASE_URL}szamla/docs/xsds/{xsd_directory}/{schema}.xsd\">"
    );

    let xml = XmlWriter::write(root, schema, children);

    match xml.invalid {
        Some(element) => Err(Error::XmlNotValid { element }),
        None => Ok(xml.out),
    }
}

/// Builds a document that follows no schema, under the given root element. Its values must be
/// [`printable`].
pub(crate) fn plain_document(root: &str, children: impl FnOnce(&mut XmlWriter)) -> String {
    let start = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{root}>");

    XmlWriter::write(start, root, children).out
}

/// The text without the characters XML 1.0 forbids.
pub(crate) fn printable(text: &str) -> String {
    text.chars()
        .filter(|&character| !is_forbidden(character))
        .collect()
}

impl XmlWriter {
    /// Writes the elements of `children` after the opened root element, and closes the root.
    fn write(start: String, root: &str, children: impl FnOnce(&mut Self)) -> Self {
        let mut xml = Self {
            out: start,
            depth: 1,
            invalid: None,
        };

        children(&mut xml);

        xml.append(&["\n</", root, ">\n"]);

        xml
    }

    /// Writes an element that holds the elements `children` writes. Without any, it collapses
    /// to `<name/>`.
    pub(crate) fn element(&mut self, name: &str, children: impl FnOnce(&mut Self)) {
        self.start_line();
        self.append(&["<", name, ">"]);

        let empty_length = self.out.len();

        self.depth += 1;
        children(self);
        self.depth -= 1;

        if self.out.len() == empty_length {
            self.out.insert(empty_length - 1, '/');
        } else {
            self.start_line();
            self.append(&["</", name, ">"]);
        }
    }

    /// Writes an element that holds `value` as text. An empty value collapses to `<name/>`.
    pub(crate) fn text(&mut self, name: &str, value: impl Display) {
        let value = value.to_string();

        if self.invalid.is_none() && value.chars().any(is_forbidden) {
            self.invalid = Some(name.to_owned());
        }

        self.start_line();

        if value.is_empty() {
            self.append(&["<", name, "/>"]);
        } else {
            self.append(&["<", name, ">", &escape(&value), "</", name, ">"]);
        }
    }

    /// Writes the element only when there is a value.
    pub(crate) fn optional(&mut self, name: &str, value: Option<impl Display>) {
        if let Some(value) = value {
            self.text(name, value);
        }
    }

    /// Writes the element as `true` only when the flag is set.
    pub(crate) fn flag(&mut self, name: &str, set: bool) {
        if set {
            self.text(name, true);
        }
    }

    fn start_line(&mut self) {
        self.out.push('\n');

        for _ in 0..self.depth {
            self.out.push_str(INDENT);
        }
    }

    fn append(&mut self, parts: &[&str]) {
        for part in parts {
            self.out.push_str(part);
        }
    }
}

/// An amount as plain digits without trailing zeros, the way the PHP package sends its floats.
/// A missing amount is empty text.
pub(crate) fn amount(value: Option<&Decimal>) -> String {
    value.map_or_else(String::new, |value| value.normalized().to_string())
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Whether XML 1.0 forbids the character in a document.
fn is_forbidden(character: char) -> bool {
    match character {
        '\t' | '\n' | '\r' => false,
        '\u{FFFE}' | '\u{FFFF}' => true,
        other => other < ' ',
    }
}
