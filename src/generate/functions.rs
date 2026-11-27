use std::collections::HashSet;

use proc_macro2::TokenStream;
use quote::quote;

use crate::{
    generate::{
        GenerationContext, generic_from_number, safe_ident,
        types::{contains_generics, generate_gleam_type_name, type_argument_bounds},
    },
    package::functions::ModuleFunction,
};

pub fn generate_module_function(
    package: &String,
    module: &String,
    name: &String,
    func: &ModuleFunction,
    config: &GenerationContext,
) -> TokenStream {
    let ident_name = safe_ident(&name);
    let param_labels: Vec<_> = func
        .parameters
        .iter()
        .enumerate()
        .map(|(i, p)| safe_ident(&p.label.clone().unwrap_or(format!("param{}", i))))
        .collect();
    let param_types: Option<Vec<_>> = func
        .parameters
        .iter()
        .map(|p| generate_gleam_type_name(&p.gtype, config))
        .collect();
    let Some(param_types) = param_types else {
        return TokenStream::new();
    };
    let Some(return_type) = generate_gleam_type_name(&func.greturn, config) else {
        return TokenStream::new();
    };

    let mut generics = HashSet::new();
    for p in &func.parameters {
        generics.extend(contains_generics(&p.gtype, config));
    }
    generics.extend(contains_generics(&func.greturn, config));
    let generic_letters: Vec<_> = generics
        .iter()
        .map(|i| safe_ident(&generic_from_number(*i)))
        .collect();
    let generics_quote = if generic_letters.len() > 0 {
        quote! {
            <#(#generic_letters: for<'js> rquickjs::FromJs<'js>),*>
        }
    } else {
        quote! {}
    };

    let mut name_and_generics = quote! {#ident_name};
    name_and_generics.extend(generics_quote);

    let api = format!("{}__{}", package, module.replace("/", "_"));

    let mut required_types = vec![return_type.clone()];
    required_types.extend(type_argument_bounds(&func.greturn, config));
    for parameter in &func.parameters {
        required_types.extend(type_argument_bounds(&parameter.gtype, config));
    }
    required_types.sort_by_key(TokenStream::to_string);
    required_types.dedup_by(|a, b| a.to_string() == b.to_string());

    quote! {
        pub fn #name_and_generics(runtime__: &gream::Runtime, #(#param_labels: #param_types),*) -> Result<#return_type, gream::RuntimeError>
        where
            #(#required_types: for<'js> rquickjs::FromJs<'js>,)*
            #(#param_types: for<'js> rquickjs::IntoJs<'js>,)*
        {
            runtime__.call(#api, #name, (#(#param_labels,)*))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::{
        GleamParameter, GleamType, GleamTypeFunction, GleamTypeNamed, GleamTypeTuple,
        GleamTypeVariable,
    };

    #[test]
    fn nested_override_types_receive_conversion_bounds() {
        let function: ModuleFunction = serde_json::from_value(serde_json::json!({
            "parameters": [],
            "return": {
                "kind": "named", "package": "example", "module": "decoder", "name": "Decoder",
                "parameters": [{
                    "kind": "named", "package": "gleam_stdlib", "module": "gleam/dict", "name": "Dict",
                    "parameters": [{"kind": "variable", "id": 0}, {"kind": "variable", "id": 1}]
                }]
            }
        })).unwrap();
        let generated = generate_module_function(
            &"example".into(),
            &"decoder".into(),
            &"dict".into(),
            &function,
            &GenerationContext::default(),
        );
        let function = syn::parse2::<syn::ItemFn>(generated).unwrap();
        let bounds = function.sig.generics.where_clause.unwrap();
        let dict_bound = bounds.predicates.iter().find(|predicate| {
            let syn::WherePredicate::Type(bound) = predicate else {
                return false;
            };
            let syn::Type::Path(path) = &bound.bounded_ty else {
                return false;
            };
            path.path.segments.last().unwrap().ident == "Dict"
        });
        assert!(dict_bound.is_some());
    }

    fn generate_with_parameter(gtype: GleamType) -> TokenStream {
        generate_module_function(
            &"test".into(),
            &"example".into(),
            &"example".into(),
            &ModuleFunction {
                parameters: vec![GleamParameter { label: None, gtype }],
                greturn: GleamType::Variable(GleamTypeVariable { id: 0 }),
            },
            &GenerationContext::default(),
        )
    }

    #[test]
    fn omits_functions_with_function_parameters() {
        let callback = GleamType::Function(GleamTypeFunction {
            parameters: vec![],
            greturn: Box::new(GleamType::Variable(GleamTypeVariable { id: 0 })),
        });
        for parameter in [
            callback.clone(),
            GleamType::Tuple(GleamTypeTuple {
                elements: vec![callback.clone()],
            }),
            GleamType::Named(GleamTypeNamed {
                name: "List".into(),
                package: "".into(),
                module: "gleam".into(),
                parameters: vec![callback],
            }),
        ] {
            assert!(generate_with_parameter(parameter).is_empty());
        }
    }

    #[test]
    fn generates_functions_with_supported_parameters() {
        let tokens = generate_with_parameter(GleamType::Variable(GleamTypeVariable { id: 0 }));
        assert!(!tokens.is_empty());
        syn::parse2::<syn::ItemFn>(tokens).unwrap();
    }
}
