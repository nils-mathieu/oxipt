//! Code generation.

use unsynn::{Ident, Literal, Span, ToTokens, TokenStream, quote};

use crate::ast;

/// Converts a rule name to the function name that will be used to parse it.
fn rule_to_parse_function_name(name: &Ident) -> Ident {
    Ident::new(&format!("__oxipt_peg_parse_{}", name), Span::call_site())
}

fn generate_regex_literal_body(regex: &str) -> TokenStream {
    // TODO: Support regexes.

    if regex.starts_with("[") && regex.ends_with("]") {
        let mut class = &regex.as_bytes()[1..regex.len() - 1];
        let mut inverted = false;
        if class.starts_with(b"^") {
            class = &class[1..];
            inverted = true;
        }

        match class.len() {
            0 => {
                if inverted {
                    quote! { true }
                } else {
                    quote! { false }
                }
            }
            1 => {
                let byte = Literal::byte_character(class[0]);
                if inverted {
                    quote! { parser.advance_if(|c| c != #byte) }
                } else {
                    quote! { parser.advance_if_eq(#byte) }
                }
            }
            _ => {
                let class_lit = Literal::byte_string(class);
                if inverted {
                    quote! { parser.advance_if(|c| !#class_lit.contains(&c)) }
                } else {
                    quote! { parser.advance_if(|c| #class_lit.contains(&c)) }
                }
            }
        }
    } else {
        todo!("Regex are not supported yet: '{regex}'")
    }
}

fn generate_string_literal_body(literal_string: &[u8]) -> TokenStream {
    match *literal_string {
        [] => quote! { true },
        [byte] => {
            let byte = Literal::byte_character(byte);
            quote! { parser.advance_if_eq(#byte) }
        }
        _ => {
            let bytes = Literal::byte_string(literal_string);
            quote! { #bytes.iter().all(|&c| parser.advance_if_eq(c)) }
        }
    }
}

fn generate_alter_body(exprs: &[ast::Expr]) -> TokenStream {
    debug_assert!(exprs.len() >= 2);

    exprs
        .iter()
        .map(generate_expr_body)
        .flat_map(|body| quote! { parser.backtrack_with(|parser| { #body }) || })
        .chain(quote! { false })
        .collect()
}

fn generate_concat_body(exprs: &[ast::Expr]) -> TokenStream {
    debug_assert!(exprs.len() >= 2);

    exprs
        .iter()
        .map(generate_expr_body)
        .flat_map(|body| quote! { ({ #body }) && })
        .chain(quote! { true })
        .collect()
}

fn generate_one_or_more_body(expr: &ast::Expr) -> TokenStream {
    let body = generate_expr_body(expr);
    quote! {
        let mut hit = false;
        while { #body } {
            hit = true;
        }
        hit
    }
}

fn generate_zero_or_more_body(expr: &ast::Expr) -> TokenStream {
    let body = generate_expr_body(expr);
    quote! {
        while { #body } {}
        true
    }
}

fn generate_zero_or_one_body(expr: &ast::Expr) -> TokenStream {
    let body = generate_expr_body(expr);
    quote! {
        _ = { #body };
        true
    }
}

fn generate_expr_body(expr: &ast::Expr) -> TokenStream {
    match expr {
        ast::Expr::Empty => quote! { true },
        ast::Expr::Alternation(exprs) => generate_alter_body(exprs),
        ast::Expr::Concat(exprs) => generate_concat_body(exprs),
        ast::Expr::Literal(lit) => generate_string_literal_body(lit),
        ast::Expr::Regex(regex) => generate_regex_literal_body(regex),
        ast::Expr::OneOrMore(expr) => generate_one_or_more_body(expr),
        ast::Expr::ZeroOrMore(expr) => generate_zero_or_more_body(expr),
        ast::Expr::ZeroOrOne(expr) => generate_zero_or_one_body(expr),
        ast::Expr::Rule(ident) => {
            let fn_name = rule_to_parse_function_name(ident);
            quote! { #fn_name(parser) }
        }
        ast::Expr::Any => {
            quote! { ::oxipt_peg::_private::builtins::any(parser) }
        }
        ast::Expr::AsciiUppercase => {
            quote! { ::oxipt_peg::_private::builtins::ascii_uppercase(parser) }
        }
        ast::Expr::AsciiLowercase => {
            quote! { ::oxipt_peg::_private::builtins::ascii_lowercase(parser) }
        }
        ast::Expr::AsciiAlphanumeric => {
            quote! { ::oxipt_peg::_private::builtins::ascii_alphanumeric(parser) }
        }
        ast::Expr::AsciiDigit => {
            quote! { ::oxipt_peg::_private::builtins::ascii_digit(parser) }
        }
        ast::Expr::AsciiAlphabetic => {
            quote! { ::oxipt_peg::_private::builtins::ascii_alphabetic(parser) }
        }
        ast::Expr::AsciiWhitespace => {
            quote! { ::oxipt_peg::_private::builtins::ascii_whitespace(parser) }
        }
        ast::Expr::AsciiPunctuation => {
            quote! { ::oxipt_peg::_private::builtins::ascii_punctuation(parser) }
        }
        ast::Expr::AsciiControl => {
            quote! { ::oxipt_peg::_private::builtins::ascii_control(parser) }
        }
    }
}

fn generate_rule(grammar: &ast::Grammar, rule: &ast::Rule) -> TokenStream {
    let rule_fn_name = rule_to_parse_function_name(&rule.name);
    let label_type = &grammar.match_label_info.name;

    let body = match &rule.content {
        ast::RuleContent::Expression(expr) => generate_expr_body(expr),
        ast::RuleContent::External(symbol) => quote! { #symbol(parser) },
    };

    if let Some(variant) = &rule.label_variant {
        quote! {
            fn #rule_fn_name(parser: &mut ::oxipt_peg::parser::Parser<'_, #label_type>) -> bool {
                parser.match_with(|parser| {
                    if { #body } {
                        Some(#label_type::#variant)
                    } else {
                        None
                    }
                })
            }
        }
    } else {
        quote! {
            fn #rule_fn_name(parser: &mut ::oxipt_peg::parser::Parser<'_, #label_type>) -> bool {
                #body
            }
        }
    }
}

fn generate_match_label_type(grammar: &ast::Grammar) -> TokenStream {
    let variants = grammar
        .rules
        .iter()
        .filter_map(|rule| rule.label_variant.as_ref())
        .map(|variant| quote! { #variant, })
        .collect::<TokenStream>();
    let enum_name = &grammar.match_label_info.name;
    let vis = &grammar.match_label_info.visibility;

    quote! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #vis enum #enum_name { #variants }
    }
}

fn generate_match_label_type_impl(grammar: &ast::Grammar) -> TokenStream {
    let type_name = &grammar.match_label_info.name;

    let match_arms = grammar
        .rules
        .iter()
        .filter(|rule| rule.label_variant.is_some())
        .map(|rule| {
            let rule_fn_name = rule_to_parse_function_name(&rule.name);
            let variant = rule.label_variant.as_ref().unwrap();
            quote! { Self::#variant => #rule_fn_name(parser), }
        })
        .collect::<TokenStream>();

    quote! {
        impl #type_name {
            /// Attempts to parse the label type using the provided parsed.
            ///
            /// Note that this function may not consume the entire available input.
            ///
            /// [`parse`]: Self::parse
            ///
            /// # Returns
            ///
            /// If the label type was successfully parsed and parsed, this function returns
            /// `true`.
            ///
            /// Otherwise, this function returns `false` and the parser is left in its
            /// original state.
            #[inline]
            pub fn parse_some(self, parser: &mut ::oxipt_peg::parser::Parser<'_, Self>) -> bool {
                match self { #match_arms }
            }

            /// Attempts to parse the label in the provided input.
            ///
            /// # Remarks
            ///
            /// This function may not consume the entire available input.
            ///
            /// # Returns
            ///
            /// This function returns the events that were generated by the parser during the
            /// operation.
            pub fn parse(self, input: &[u8]) -> Vec<::oxipt_peg::parser::Event<Self>> {
                let mut parser = ::oxipt_peg::parser::Parser::new(input);
                self.parse_some(&mut parser);
                parser.finish()
            }
        }
    }
}

/// Generates a parser from the provided grammar.
pub fn generate_parser(grammar: ast::Grammar) -> proc_macro::TokenStream {
    let mut result = TokenStream::new();

    result.extend(generate_match_label_type(&grammar));

    for rule in grammar.rules.iter() {
        result.extend(generate_rule(&grammar, rule));
    }

    result.extend(generate_match_label_type_impl(&grammar));

    result.into()
}
