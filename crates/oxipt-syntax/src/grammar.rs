//! Defines the grammar of the Oxipt language.

use oxipt_peg::parser::Event;

oxipt_peg::grammar! {
    pub enum MatchLabel;

    //
    // TOKENS
    //

    // Delimiters
    OpenParen = "(";
    CloseParen = ")";
    OpenBrace = "{";
    CloseBrace = "}";
    OpenBracket = "[";
    CloseBracket = "]";

    // Punctuation
    Colon2 = "::";
    Colon = ":";
    Comma = ",";
    Arrow = "->";
    Semicolon = ";";

    // Keywords
    Fn = "fn";

    // Other
    Ident = (ASCII_ALPHABETIC | "_") (ASCII_ALPHANUMERIC | "_")*;

    //
    // LITERALS
    //

    StrLiteral = "\"" r#"[^"]"#* "\"";

    //
    // TRIVIA
    //

    #[silent]
    Whitespace = ASCII_WHITESPACE*;

    #[silent]
    Tr = Whitespace;

    //
    // GENERAL CONSTRUCTS
    //

    SymbolPath = Colon2? Tr Ident (Tr Colon2 Tr Ident)*;

    TypeRef = SymbolPath;

    //
    // ENTRY POINT
    //

    FileRoot = Decl*;

    //
    // DECLARATIONS
    //

    #[silent]
    Decl = FnDecl;

    //
    // FUNCTION DECLARATION
    //

    FnParam = Ident Tr Colon Tr TypeRef;

    FnRetType = Arrow Tr TypeRef;

    FnDecl = Fn Tr Ident Tr OpenParen (Tr FnParam Tr Comma)* Tr FnParam? Tr CloseParen Tr FnRetType? Tr Block;

    //
    // EXPRESSION
    //

    Expr =
        Block
        | FnCall
        | SymbolPath
        | StrLiteral;

    Block = OpenBrace Tr Stmt* Tr CloseBrace;

    FnCall = SymbolPath Tr OpenParen (Tr Expr Tr Colon)* Tr Expr? Tr CloseParen;

    //
    // STATEMENTS
    //

    Stmt = EvalExpr;

    EvalExpr = Expr Tr Semicolon?;
}

/// Parses the provided input source code.
#[inline]
pub fn parse(input: &[u8]) -> Vec<Event<MatchLabel>> {
    MatchLabel::FileRoot.parse(input)
}
