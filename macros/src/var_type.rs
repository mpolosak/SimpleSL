use itertools::Itertools;
use pest::{Parser, iterators::Pair};
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use simplesl_parser::{Rule, SimpleSLParser, unexpected};

pub fn type_quote(item: &TokenStream) -> TokenStream2 {
    let item_str = item.to_string();
    type_from_str(&item_str)
}

pub fn type_from_str(item_str: &str) -> TokenStream2 {
    let pair = SimpleSLParser::parse(Rule::r#type_ident, item_str)
        .unwrap_or_else(|error| panic!("{error}"))
        .next()
        .unwrap();
    type_token_from_pair(pair)
}

fn type_token_from_pair(pair: Pair<Rule>) -> TokenStream2 {
    match pair.as_rule() {
        Rule::bool_type => quote!(simplesl::variable::Type::Bool),
        Rule::int_type => quote!(simplesl::variable::Type::Int),
        Rule::float_type => quote!(simplesl::variable::Type::Float),
        Rule::string_type => quote!(simplesl::variable::Type::String),
        Rule::any => quote!(simplesl::variable::Type::Any),
        Rule::never => quote!(simplesl::variable::Type::Never),
        Rule::multi_ident => pair
            .into_inner()
            .map(|pair| type_token_from_pair(pair))
            .reduce(|acc, curr| quote!(#acc | # curr))
            .unwrap(),
        Rule::array_type_ident => {
            let element_type = pair.into_inner().next().map_or_else(
                || quote!(simplesl::variable::Type::Never),
                type_token_from_pair,
            );
            quote!(simplesl::variable::Type::Array((#element_type).into()))
        }
        Rule::tuple_type_ident => {
            let elements = pair
                .into_inner()
                .map(type_token_from_pair)
                .reduce(|acc, curr| quote!(#acc, # curr));
            quote!(simplesl::variable::Type::Tuple([#elements].into()))
        }
        Rule::function_type_ident => {
            let mut pairs = pair.into_inner();
            let params_pair = pairs.next().unwrap();
            let (params, param_names) = if params_pair.as_rule() == Rule::function_type_params_ident
            {
                function_type_params_tokens(params_pair)
            } else {
                let params = type_token_from_pair(params_pair);
                (
                    params,
                    quote!(
                        std::iter::repeat_n(None, params.len())
                            .collect::<std::sync::Arc<[Option<std::sync::Arc<str>>]>>()
                    ),
                )
            };
            let return_type = pairs.next().map(type_token_from_pair).unwrap();
            quote!({
                let params: std::sync::Arc<[simplesl::variable::Type]> = #params;
                let param_names: std::sync::Arc<[Option<std::sync::Arc<str>>]> = #param_names;
                simplesl::variable::Type::Function(
                    simplesl::variable::FunctionType {
                        params,
                        param_names,
                        return_type: #return_type
                    }.into()
                )
            })
        }
        Rule::ident => {
            let ident = format_ident!("{}", pair.as_str());
            quote!(#ident)
        }
        Rule::function_type_params_ident => {
            let (types, names) = function_type_params_tokens(pair);
            quote!((#types, #names))
        }
        Rule::mut_type_ident => {
            let return_type = pair.into_inner().next().map(type_token_from_pair).unwrap();
            quote!(simplesl::variable::Type::Mut(#return_type.into()))
        }
        Rule::struct_type_ident => {
            let fields = pair
                .into_inner()
                .tuples()
                .map(|(ident, var_type)| {
                    let ident = ident.as_str();
                    let var_type = type_token_from_pair(var_type);
                    quote!((#ident.into(), #var_type))
                })
                .reduce(|acc, curr| quote!(#acc, # curr));
            quote!(simplesl::variable::Type::Struct(
                simplesl::variable::StructType::from([#fields])
            ))
        }
        Rule::tagged_type_ident => {
            let mut inner = pair.into_inner();
            let tag = inner.next().unwrap().as_str();
            let Some(payload) = inner.next() else {
                return quote!(simplesl::variable::Type::from(
                    simplesl::variable::TaggedType::without_payload(#tag)
                ));
            };
            let payload = type_token_from_pair(payload);
            quote!(simplesl::variable::Type::from(
                simplesl::variable::TaggedType::with_payload(#tag, #payload)
            ))
        }
        rule => unexpected!(rule),
    }
}

fn function_type_params_tokens(pair: Pair<Rule>) -> (TokenStream2, TokenStream2) {
    let (types, names): (Vec<_>, Vec<_>) = pair
        .into_inner()
        .map(|param| {
            let mut inner = param.into_inner();
            let first = inner.next().unwrap();
            if let Some(var_type) = inner.next() {
                let name = first.as_str();
                (
                    type_token_from_pair(var_type),
                    quote!(Some(std::sync::Arc::<str>::from(#name))),
                )
            } else {
                (type_token_from_pair(first), quote!(None))
            }
        })
        .unzip();
    (quote!([#(#types),*].into()), quote!([#(#names),*].into()))
}
