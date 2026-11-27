use std::collections::HashSet;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::{
    generate::{GenerationContext, generic_from_number, safe_ident, tokens_from_module},
    package::GleamType,
};

pub fn generate_gleam_type_name(
    gtype: &GleamType,
    config: &GenerationContext,
) -> Option<TokenStream> {
    Some(match gtype {
        GleamType::Named(named) => {
            if config.unsupported_types.contains(&(
                named.package.clone(),
                named.module.clone(),
                named.name.clone(),
            )) {
                return None;
            }
            let root = safe_ident(&config.out_entry_module);
            let package = safe_ident(match named.package.len() {
                0 => "__builtin__",
                _ => &named.package,
            });
            let module = tokens_from_module(named.module.clone());

            let name = safe_ident(&named.name);
            let parameters: Vec<_> = named
                .parameters
                .iter()
                .map(|p| generate_gleam_type_name(p, config))
                .collect::<Option<_>>()?;

            quote! {
                crate::#root::#package::#module::#name<#(#parameters),*>
            }
        }
        GleamType::Tuple(tuple) => {
            let arity = tuple.elements.len();
            match arity {
                0 => return Some(quote! { () }),
                2..=9 => {}
                _ => return None,
            }
            let element_types: Vec<_> = tuple
                .elements
                .iter()
                .map(|e| generate_gleam_type_name(e, config))
                .collect::<Option<_>>()?;

            let root = safe_ident(&config.out_entry_module);
            let name = format_ident!("Tuple{}", arity);
            quote! { crate::#root::__builtin__::gleam::#name<#(#element_types),*> }
        }
        GleamType::Variable(variable) => {
            let ident = safe_ident(&generic_from_number(variable.id));

            quote! {#ident}
        }
        GleamType::Function(_) => return None,
    })
}

pub fn contains_generics(gtype: &GleamType, config: &GenerationContext) -> HashSet<u64> {
    match gtype {
        GleamType::Named(named) => named.parameters.iter().fold(HashSet::new(), |mut h, e| {
            h.extend(contains_generics(e, config));
            h
        }),
        GleamType::Tuple(tuple) => tuple.elements.iter().fold(HashSet::new(), |mut h, e| {
            h.extend(contains_generics(e, config));
            h
        }),
        GleamType::Variable(variable) => HashSet::from([variable.id]),
        GleamType::Function(function) => {
            let h = contains_generics(&function.greturn, config);
            function.parameters.iter().fold(h, |mut h, e| {
                h.extend(contains_generics(e, config));
                h
            })
        }
    }
}

/// Collect nested type arguments for generated function conversion bounds.
pub fn type_argument_bounds(gtype: &GleamType, config: &GenerationContext) -> Vec<TokenStream> {
    let mut bounds = Vec::new();
    match gtype {
        GleamType::Named(named) => {
            for parameter in &named.parameters {
                if let Some(tokens) = generate_gleam_type_name(parameter, config) {
                    bounds.push(tokens);
                }
                bounds.extend(type_argument_bounds(parameter, config));
            }
        }
        GleamType::Tuple(tuple) => {
            for element in &tuple.elements {
                bounds.extend(type_argument_bounds(element, config));
            }
        }
        _ => {}
    }
    bounds
}
