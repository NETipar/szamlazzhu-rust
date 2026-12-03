/// What stops a request from being built. The messages mirror the szamlazz.hu SDK's.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    /// A delivery note or a corrective invoice asks for the simplified invoice image.
    #[error(
        "Egyszerűsített számlaképet szállítólevél és helyesbítő számla esetén nem lehet használni"
    )]
    SimpleItemsNotAllowed,

    /// A value holds a character that XML cannot carry, such as a control character.
    #[error("Az összeállított XML nem érvényes: tiltott karakter a(z) `{element}` elemben")]
    XmlNotValid {
        /// The element whose value holds the character.
        element: String,
    },
}
