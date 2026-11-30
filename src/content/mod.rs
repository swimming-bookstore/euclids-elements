pub mod book1;
pub mod book2;
pub mod book3;

pub const BOOKS: [u8; 13] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];

/// One spoken sentence. `*AB*` italic, `{[Post. 3]}` right-margin citation.
/// `*angle(DCE)*` is an angle object: the letters are spoken, the wrapper
/// is the kind, so a triangle of the same letters is not lit.
/// `*triangle(DBC)*` is the same idea for a triangle that "equal to" would
/// otherwise light as an angle (I.39, I.40).
/// `*parallelogram(EH)*` and `*rectangle(BH)*` name the figure by opposite
/// corners. The straight-line between the letters is not the ink.
/// `para` groups sentences into Fitzpatrick’s paragraphs for reading.
/// A phrase that is only `# …` is a centered plate label (Corollary), not a
/// spoken sentence. The `#` is the marker; the rest is the heading.
#[derive(Clone, Copy, Debug)]
pub struct Phrase {
    pub para: u8,
    pub text: &'static str,
}

pub const fn s(para: u8, text: &'static str) -> Phrase {
    Phrase { para, text }
}

/// Centered plate label. Not spoken, and not part of the paragraph under it.
pub const fn h(para: u8, text: &'static str) -> Phrase {
    Phrase { para, text }
}

#[derive(Clone, Copy, Debug)]
pub struct Proposition {
    pub book: u8,
    pub number: u8,
    pub enunciation: &'static str,
    pub phrases: &'static [Phrase],
    pub figure: fn() -> crate::figure::Diagram,
}

pub fn propositions_in(book: u8) -> &'static [Proposition] {
    match book {
        1 => book1::PROPOSITIONS,
        2 => book2::PROPOSITIONS,
        3 => book3::PROPOSITIONS,
        _ => &[],
    }
}

pub fn get(book: u8, number: u8) -> Option<&'static Proposition> {
    propositions_in(book).iter().find(|p| p.number == number)
}
