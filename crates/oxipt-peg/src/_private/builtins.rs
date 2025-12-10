//! Defines the builtins that are available when defining a grammar.

use crate::parser::Parser;

/// Matches any character.
pub fn any<L>(parser: &mut Parser<L>) -> bool {
    if parser.peek().is_some() {
        parser.advance();
        true
    } else {
        false
    }
}

/// Matches any ASCII alphabetic character.
pub fn ascii_alphabetic<L>(parser: &mut Parser<L>) -> bool {
    parser.advance_if(|c| c.is_ascii_alphabetic())
}

/// Matches any ASCII alphanumeric character.
pub fn ascii_alphanumeric<L>(parser: &mut Parser<L>) -> bool {
    parser.advance_if(|c| c.is_ascii_alphanumeric())
}

/// Matches any ASCII digit character.
pub fn ascii_digit<L>(parser: &mut Parser<L>) -> bool {
    parser.advance_if(|c| c.is_ascii_digit())
}

/// Matches any ASCII whitespace character.
pub fn ascii_whitespace<L>(parser: &mut Parser<L>) -> bool {
    parser.advance_if(|c| c.is_ascii_whitespace())
}

/// Matches any ASCII punctuation character.
pub fn ascii_punctuation<L>(parser: &mut Parser<L>) -> bool {
    parser.advance_if(|c| c.is_ascii_punctuation())
}

/// Matches any ASCII control character.
pub fn ascii_control<L>(parser: &mut Parser<L>) -> bool {
    parser.advance_if(|c| c.is_ascii_control())
}

/// Matches any ASCII lowercase character.
pub fn ascii_lowercase<L>(parser: &mut Parser<L>) -> bool {
    parser.advance_if(|c| c.is_ascii_lowercase())
}

/// Matches any ASCII uppercase character.
pub fn ascii_uppercase<L>(parser: &mut Parser<L>) -> bool {
    parser.advance_if(|c| c.is_ascii_uppercase())
}
