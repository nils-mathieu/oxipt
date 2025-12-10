//! Proc macro for the `oxipt-peg` crate.

#![allow(clippy::result_large_err)]

use proc_macro::TokenStream;

mod ast;
mod codegen;

/// Generates a parser from the provided grammar.
#[proc_macro]
pub fn grammar(input: TokenStream) -> TokenStream {
    match self::ast::parse(input) {
        Ok(ok) => self::codegen::generate_parser(ok),
        Err(err) => panic!("{err:?}"),
    }
}
