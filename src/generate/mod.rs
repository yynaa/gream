use crate::{
    generate::module_tree::ModuleTree,
    package::{PackageModule, PackageRoot},
};

mod config;
pub(self) mod functions;
mod module_tree;
pub(self) mod module_types;
pub(self) mod types;

pub use config::GenerationConfig;
pub(crate) use config::GenerationContext;
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::Ident;

pub fn generate_code_from_package(package: PackageRoot, config: &GenerationContext) -> TokenStream {
    let tree = ModuleTree::from_definitions(package.modules);
    write_module_tree(&package.name, &package.name, &tree, config)
}

fn write_module_tree(
    package: &String,
    name: &String,
    module_tree: &ModuleTree,
    config: &GenerationContext,
) -> TokenStream {
    let mut internal_code = quote! {};

    if let Some((path, pm)) = &module_tree.module {
        internal_code.extend(write_package_module(package, path, pm, config));
    }

    for (child_name, child) in &module_tree.children {
        internal_code.extend(write_module_tree(package, child_name, child, config));
    }

    let ident_name = safe_ident(name);
    quote! {
        pub mod #ident_name {
            #internal_code
        }
    }
}

fn write_package_module(
    package: &String,
    module: &String,
    package_module: &PackageModule,
    config: &GenerationContext,
) -> TokenStream {
    let mut module_code = quote! {};

    for (gtype_name, gtype) in &package_module.types {
        let key = (package.clone(), module.clone(), gtype_name.clone());
        if let Some(tokens) = config.type_overrides.get(&key) {
            module_code.extend(tokens.clone());
            continue;
        }
        if config.unsupported_types.contains(&key) {
            continue;
        }
        module_code.extend(module_types::generate_module_type(
            package, module, gtype_name, gtype, config,
        ));
    }

    for (func_name, func) in &package_module.functions {
        module_code.extend(functions::generate_module_function(
            package, module, func_name, func, config,
        ));
    }

    module_code
}

pub(crate) fn generic_from_number(mut n: u64) -> String {
    let mut s = Vec::new();
    loop {
        s.push(b'A' + (n % 26) as u8);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap()
}

pub(crate) fn tokens_from_module(module: String) -> TokenStream {
    match module.len() {
        0 => {
            let ident = format_ident!("{}", "__root__".to_string());
            quote! {#ident}
        }
        _ => {
            let clone = module.clone();
            let split: Vec<_> = clone.split("/").collect();
            let mut tokens = quote! {};
            for (i, s) in split.iter().enumerate() {
                let ident = format_ident!("{}", s);
                tokens.extend(quote! {#ident});
                if i < split.len() - 1 {
                    tokens.extend(quote! {::});
                }
            }
            tokens
        }
    }
}

pub(crate) fn safe_ident(name: &str) -> Ident {
    match name {
        "self" | "Self" | "super" | "crate" => Ident::new(&format!("{name}_"), Span::call_site()),
        _ if syn::parse_str::<Ident>(name).is_err() => Ident::new_raw(name, Span::call_site()),
        _ => Ident::new(name, Span::call_site()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_dict_override_can_be_replaced_by_the_caller() {
        let package: PackageRoot = serde_json::from_value(serde_json::json!({
            "name": "gleam_stdlib", "version": "1", "modules": {
                "gleam/dict": {
                    "types": { "Dict": { "parameters": 2, "constructors": [] } },
                    "functions": {}
                }
            }
        }))
        .unwrap();
        let mut config = GenerationContext::default();
        let generated = generate_code_from_package(package.clone(), &config);
        let generated = prettyplease::unparse(&syn::parse2::<syn::File>(generated).unwrap());
        assert!(generated.contains("pub use gream::overrides::gleam_stdlib::Dict;"));
        assert!(!generated.contains("pub enum Dict"));

        config.type_overrides.insert(
            ("gleam_stdlib".into(), "gleam/dict".into(), "Dict".into()),
            quote! { pub struct Dict<K, V>(pub K, pub V); },
        );
        let generated = generate_code_from_package(package, &config);
        let generated = prettyplease::unparse(&syn::parse2::<syn::File>(generated).unwrap());
        assert!(generated.contains("pub struct Dict<K, V>"));
        assert!(!generated.contains("gream::overrides::gleam_stdlib::Dict"));
    }

    #[test]
    fn overrides_replace_all_type_output_and_match_the_full_key() {
        let package: PackageRoot = serde_json::from_value(serde_json::json!({
            "name": "example", "version": "1", "modules": {
                "gleam/dict": {
                    "types": { "Dict": { "parameters": 2, "constructors": [] } },
                    "functions": {}
                }
            }
        }))
        .unwrap();
        let mut config = GenerationContext::default();
        let replacement = quote! {
            pub struct Dict<K, V>(pub K, pub V);
            impl<K, V> Dict<K, V> {
                pub fn custom_method(&self) {}
            }
        };
        config.type_overrides.insert(
            ("example".into(), "gleam/dict".into(), "Dict".into()),
            replacement.clone(),
        );

        let module = &package.modules["gleam/dict"];
        let generated = write_package_module(&package.name, &"gleam/dict".into(), module, &config);
        assert_eq!(generated.to_string(), replacement.to_string());
        syn::parse2::<syn::File>(generated).unwrap();

        for (package, module_path) in [("other", "gleam/dict"), ("example", "other")] {
            let generated =
                write_package_module(&package.into(), &module_path.into(), module, &config);
            let generated = prettyplease::unparse(&syn::parse2::<syn::File>(generated).unwrap());
            assert!(generated.contains("pub enum Dict"));
            assert!(generated.contains("rquickjs::FromJs"));
            assert!(!generated.contains("custom_method"));
        }
    }

    #[test]
    fn overrides_restore_unsupported_types_and_their_dependents() {
        let packages = packages_with_unsupported_types();
        let mut config = GenerationContext::default();
        config.find_unsupported_types(&packages);
        assert_eq!(config.unsupported_types.len(), 2);

        config.type_overrides.insert(
            ("callbacks".into(), "api".into(), "Handler".into()),
            quote! { pub struct Handler; },
        );
        config.find_unsupported_types(&packages);
        assert!(config.unsupported_types.is_empty());

        let code: TokenStream = packages
            .into_iter()
            .map(|package| generate_code_from_package(package, &config))
            .collect();
        let generated = prettyplease::unparse(&syn::parse2::<syn::File>(code).unwrap());
        for expected in [
            "pub struct Handler;",
            "pub struct Wrapper",
            "pub fn takes_wrapper",
            "pub fn returns_wrapper",
        ] {
            assert!(generated.contains(expected), "missing {expected}");
        }
        assert!(generated.contains("crate::gleam::callbacks::api::Handler"));
        assert!(!generated.contains("FromJs<'js> for Handler"));
        assert!(!generated.contains("pub fn returns_callback"));
    }

    fn packages_with_unsupported_types() -> Vec<PackageRoot> {
        serde_json::from_value(serde_json::json!([
            {
                "name": "callbacks", "version": "1", "modules": {
                    "api": {
                        "types": {
                            "Handler": { "parameters": 0, "constructors": [
                                { "name": "Handler", "parameters": [{ "type": {
                                    "kind": "fn", "parameters": [],
                                    "return": { "kind": "tuple", "elements": [] }
                                }}] }
                            ] }
                        },
                        "functions": {}
                    }
                }
            },
            {
                "name": "consumer", "version": "1", "modules": {
                    "api": {
                        "types": {
                            "Wrapper": { "parameters": 0, "constructors": [
                                { "name": "Wrapper", "parameters": [{ "type": {
                                    "kind": "named", "package": "callbacks", "module": "api",
                                    "name": "Handler", "parameters": []
                                }}] }
                            ] },
                            "Recursive": { "parameters": 0, "constructors": [
                                { "name": "End", "parameters": [] },
                                { "name": "Next", "parameters": [{ "type": {
                                    "kind": "named", "package": "consumer", "module": "api",
                                    "name": "Recursive", "parameters": []
                                }}] }
                            ] }
                        },
                        "functions": {
                            "takes_wrapper": { "parameters": [{ "type": {
                                "kind": "named", "package": "consumer", "module": "api",
                                "name": "Wrapper", "parameters": []
                            }}], "return": { "kind": "tuple", "elements": [] } },
                            "returns_wrapper": { "parameters": [], "return": {
                                "kind": "named", "package": "consumer", "module": "api",
                                "name": "Wrapper", "parameters": []
                            } },
                            "returns_callback": { "parameters": [], "return": {
                                "kind": "fn", "parameters": [],
                                "return": { "kind": "tuple", "elements": [] }
                            } },
                            "supported": { "parameters": [],
                                "return": { "kind": "tuple", "elements": [] }
                            }
                        }
                    }
                }
            }
        ]))
        .unwrap()
    }

    #[test]
    fn omits_unsupported_types_and_their_dependents_across_packages() {
        let packages = packages_with_unsupported_types();
        let mut config = GenerationContext::default();
        config.find_unsupported_types(&packages);
        assert_eq!(config.unsupported_types.len(), 2);

        let code: TokenStream = packages
            .into_iter()
            .map(|package| generate_code_from_package(package, &config))
            .collect();
        let parsed = syn::parse2::<syn::File>(code).unwrap();
        let generated = prettyplease::unparse(&parsed);
        for omitted in [
            "Handler",
            "Wrapper",
            "takes_wrapper",
            "returns_wrapper",
            "returns_callback",
        ] {
            assert!(
                !generated.contains(omitted),
                "unexpected {omitted}: {generated}"
            );
        }
        assert!(generated.contains("pub fn supported"));
        assert!(generated.contains("pub enum Recursive"));
    }
}
