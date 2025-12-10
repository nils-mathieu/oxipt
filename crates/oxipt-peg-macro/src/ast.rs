use {
    convert_case::{Case, Casing},
    unsynn::{Ident, Parse, Span, ToTokens},
};

pub mod parse_tree {
    use unsynn::{
        BracketGroupContaining, Cons, Ident, LeftAssocExpr, Literal, Many, Optional,
        ParenthesisGroupContaining, unsynn,
    };

    unsynn! {
        pub operator ZeroOrMore = "*";
        pub operator OneOrMore = "+";
        pub operator ZeroOrOne = "?";
        pub operator Alternation = "|";
        pub operator DefineRule = "=";
        pub operator StartAttribute = "#";
        pub operator Semicolon = ";";
        pub keyword Pub = "pub";
        pub keyword Enum = "enum";
        pub keyword Extern = "extern";

        pub enum ExprAtom {
            Literal(Literal),
            Rule(Ident),
            Group(ParenthesisGroupContaining<Box<ExprAlter>>)
        }

        pub enum Suffix {
            ZeroOrMore(ZeroOrMore),
            OneOrMore(OneOrMore),
            ZeroOrOne(ZeroOrOne),
        }

        pub type ExprPostfix = Cons<ExprAtom, Optional<Suffix>>;

        pub type ExprConcat = Many<ExprPostfix>;

        pub type ExprAlter = LeftAssocExpr<ExprConcat, Alternation>;

        #[derive(Clone)]
        pub struct Visibility {
            pub pub_: Optional<Pub>,
        }

        pub struct AttributeContent {
            pub name: Ident,
        }

        pub struct Attribute {
            pub start: StartAttribute,
            pub content: BracketGroupContaining<AttributeContent>,
        }

        pub struct Rule {
            pub attributes: Vec<Attribute>,
            pub name: Ident,
            pub define_op: DefineRule,
            pub expr: ExprAlter,
            pub semicolon: Semicolon,
        }

        pub struct ExternRule {
            pub attributes: Vec<Attribute>,
            pub extern_: Extern,
            pub name: Ident,
            pub define_op: DefineRule,
            pub symbol: Ident,
            pub semicolon: Semicolon,
        }

        pub struct MatchLabelInfo {
            pub visibility: Visibility,
            pub enum_: Enum,
            pub name: Ident,
            pub semicolon: Semicolon,
        }

        pub enum Declaration {
            Extern(ExternRule),
            Rule(Rule),
        }

        pub struct Grammar {
            pub match_label_info: Optional<MatchLabelInfo>,
            pub declarations: Vec<Declaration>,
        }
    }
}

/// An expression.
pub enum Expr {
    /// The empty expression.
    ///
    /// This matches everything without consuming any input.
    Empty,
    /// A string literal.
    Literal(Vec<u8>),
    /// A regex literal.
    Regex(String),
    /// A rule reference.
    Rule(Ident),
    /// The concatenation of multiple expressions.
    Concat(Vec<Expr>),
    /// The alternation of multiple expressions.
    Alternation(Vec<Expr>),
    /// One or more expressions.
    OneOrMore(Box<Expr>),
    /// Zero or more expressions.
    ZeroOrMore(Box<Expr>),
    /// Zero or one expression.
    ZeroOrOne(Box<Expr>),

    // Pre-defined character classes.
    Any,
    AsciiUppercase,
    AsciiLowercase,
    AsciiAlphabetic,
    AsciiDigit,
    AsciiAlphanumeric,
    AsciiWhitespace,
    AsciiPunctuation,
    AsciiControl,
}

/// Stores information about the generated match label type.
#[derive(Debug, Clone)]
pub struct MatchLabelInfo {
    /// The visibility of the generated label type.
    pub visibility: parse_tree::Visibility,
    /// The name of the generated label type.
    pub name: Ident,
}

impl Default for MatchLabelInfo {
    fn default() -> Self {
        Self {
            visibility: parse_tree::Visibility::parse(&mut "".to_token_iter()).unwrap(),
            name: Ident::new("MatchLabel", Span::call_site()),
        }
    }
}

/// The content of a rule.
pub enum RuleContent {
    /// The rule is defined externally.
    ///
    /// The name of the rule is the name of the function to call when matching.
    External(Ident),

    /// The rule is defined internally.
    ///
    /// The content of the rule is defined by the provided expression.
    Expression(Expr),
}

/// A rule defined in the grammar.
pub struct Rule {
    /// The name of the variant that the match label type should use for this rule.
    ///
    /// This is only present for non-silent rules.
    pub label_variant: Option<Ident>,
    /// The name of the rule.
    pub name: Ident,
    /// The content of the rule.
    pub content: RuleContent,
}

/// Contains the complete grammar.
pub struct Grammar {
    /// Contains information about the match label type to generate.
    ///
    /// If not specified, this contains a default match label type.
    pub match_label_info: MatchLabelInfo,
    /// The list of rules defined in the grammar.
    pub rules: Vec<Rule>,
}

fn escape_characters(s: &str) -> String {
    s.replace(r"\\", r"\")
        .replace(r#"\""#, "\"")
        .replace(r"\n", "\n")
        .replace(r"\t", "\t")
        .replace(r"\r", "\r")
}

fn parse_expr_atom(parsed: &parse_tree::ExprAtom) -> Expr {
    match parsed {
        parse_tree::ExprAtom::Literal(lit) => {
            let s = lit.to_string();

            if s.starts_with("\"") && s.ends_with("\"") {
                Expr::Literal(escape_characters(&s[1..s.len() - 1]).into())
            } else if s.starts_with("b\"") && s.ends_with("\"") {
                Expr::Literal(escape_characters(&s[2..s.len() - 1]).into())
            } else if s.starts_with("r\"") && s.ends_with("\"") {
                Expr::Regex(s[2..s.len() - 1].into())
            } else if s.starts_with("r#\"") && s.ends_with("\"#") {
                Expr::Regex(s[3..s.len() - 2].into())
            } else {
                panic!("Invalid literal")
            }
        }
        parse_tree::ExprAtom::Group(group) => parse_expr_alter(&group.content),
        parse_tree::ExprAtom::Rule(rule) => match rule.to_string().as_str() {
            "ANY" => Expr::Any,
            "ASCII_UPPERCASE" => Expr::AsciiUppercase,
            "ASCII_LOWERCASE" => Expr::AsciiLowercase,
            "ASCII_ALPHABETIC" => Expr::AsciiAlphabetic,
            "ASCII_DIGIT" => Expr::AsciiDigit,
            "ASCII_ALPHANUMERIC" => Expr::AsciiAlphanumeric,
            "ASCII_WHITESPACE" => Expr::AsciiWhitespace,
            "ASCII_CONTROL" => Expr::AsciiControl,
            "ASCII_GRAPHIC" => Expr::AsciiPunctuation,
            _ => Expr::Rule(rule.clone()),
        },
    }
}

fn parse_expr_postfix(parsed: &parse_tree::ExprPostfix) -> Expr {
    let atom = parse_expr_atom(&parsed.first);

    match parsed.second.iter().next() {
        Some(postfix) => match postfix.value {
            parse_tree::Suffix::OneOrMore(_) => Expr::OneOrMore(Box::new(atom)),
            parse_tree::Suffix::ZeroOrMore(_) => Expr::ZeroOrMore(Box::new(atom)),
            parse_tree::Suffix::ZeroOrOne(_) => Expr::ZeroOrOne(Box::new(atom)),
        },
        None => atom,
    }
}

fn parse_expr_concat(parsed: &parse_tree::ExprConcat) -> Expr {
    match parsed.len() {
        0 => Expr::Empty,
        1 => parse_expr_postfix(&parsed.iter().next().unwrap().value),
        _ => Expr::Concat(
            parsed
                .iter()
                .map(|expr| parse_expr_postfix(&expr.value))
                .collect(),
        ),
    }
}

fn parse_expr_alter(parsed: &parse_tree::ExprAlter) -> Expr {
    match parsed.len() {
        0 => Expr::Empty,
        1 => parse_expr_concat(&parsed.iter().next().unwrap().value),
        _ => Expr::Alternation(
            parsed
                .iter()
                .map(|expr| parse_expr_concat(&expr.value))
                .collect(),
        ),
    }
}

fn has_silent_attribute(parsed: &[parse_tree::Attribute]) -> bool {
    parsed.iter().any(|x| x.content.content.name == "silent")
}

fn variant_for_name(name: &Ident) -> Ident {
    Ident::new(&name.to_string().to_case(Case::Pascal), name.span())
}

fn parse_external_rule(parsed: &parse_tree::ExternRule) -> Rule {
    Rule {
        label_variant: (!has_silent_attribute(&parsed.attributes))
            .then(|| variant_for_name(&parsed.name)),
        name: parsed.name.clone(),
        content: RuleContent::External(parsed.symbol.clone()),
    }
}

fn parse_rule(parsed: &parse_tree::Rule) -> Rule {
    Rule {
        label_variant: (!has_silent_attribute(&parsed.attributes))
            .then(|| variant_for_name(&parsed.name)),
        name: parsed.name.clone(),
        content: RuleContent::Expression(parse_expr_alter(&parsed.expr)),
    }
}

fn parse_match_label_info(parsed: &parse_tree::MatchLabelInfo) -> MatchLabelInfo {
    MatchLabelInfo {
        visibility: parsed.visibility.clone(),
        name: parsed.name.clone(),
    }
}

/// Parses the provided token stream into a grammar.
pub fn parse(token: proc_macro::TokenStream) -> unsynn::Result<Grammar> {
    let parsed_grammar =
        parse_tree::Grammar::parse(&mut unsynn::TokenStream::from(token).into_token_iter())?;

    let match_label_info = match parsed_grammar.match_label_info.iter().next() {
        Some(info) => parse_match_label_info(&info.value),
        None => MatchLabelInfo::default(),
    };

    let rules = parsed_grammar
        .declarations
        .iter()
        .map(|decl| match decl {
            parse_tree::Declaration::Rule(rule) => parse_rule(rule),
            parse_tree::Declaration::Extern(rule) => parse_external_rule(rule),
        })
        .collect();

    Ok(Grammar {
        match_label_info,
        rules,
    })
}
