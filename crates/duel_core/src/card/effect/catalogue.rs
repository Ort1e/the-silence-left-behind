//! The words of the card language as data: what `#[derive(Catalogue)]` (`duel_core_macros`) reads from `Trigger`,
//! `Cost` and `Action`, so that the dev tools show each word's doc comment without reading the sources.

/// One variant of an enum of the language.
#[derive(Debug, Clone, Copy)]
pub struct Variant {
    pub name: &'static str,
    /// Its doc comment, joined in one paragraph; empty if it has none.
    pub doc: &'static str,
    pub fields: &'static [VariantField],
}

/// One field of a variant.
#[derive(Debug, Clone, Copy)]
pub struct VariantField {
    /// Its name, or its position in a tuple variant.
    pub name: &'static str,
    /// Its type, as written.
    pub ty: &'static str,
    pub doc: &'static str,
}
