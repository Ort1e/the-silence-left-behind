//! The shared words of the collection and gear books.

super::keys::keys! { "Book";
pub enum Book {
    /// The button that closes the book on its cover.
    Close,
    /// The button that opens the contents spread.
    Contents,
    /// A numbered entry in the content table.
    Entry { n: usize, name: String },
}}
