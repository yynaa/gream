use std::collections::{HashMap, HashSet};

use proc_macro2::TokenStream;

use super::types::generate_gleam_type_name;
use crate::package::PackageRoot;

/// Options for [`crate::build_gleam_interface`].
///
/// The default generates a `gleam` module and uses Rust overrides for the standard
/// library's `Dict`, `Set`, and `Decoder` types.
///
/// ```
/// let config = gream::GenerationConfig {
///     out_entry_module: "bindings".into(),
///     ..gream::GenerationConfig::default()
/// };
/// assert_eq!(config.out_entry_module, "bindings");
/// ```
#[derive(Debug)]
pub struct GenerationConfig {
    /// Generated Rust module name and output filename stem. Defaults to `gleam`.
    /// Must be a valid Rust identifier; use this name with [`crate::include_generated!`].
    pub out_entry_module: String,
    /// Complete replacement items, keyed by (package, Gleam module path, type name).
    /// Tokens are inserted into the original module and must define the original
    /// type name, generic parameters, and any required conversion implementations.
    /// Defaults include stdlib `Dict`, `Set`, and `Decoder` overrides;
    /// inserting the same key replaces one.
    ///
    /// ```
    /// use gream::GenerationConfig;
    ///
    /// let mut config = GenerationConfig::default();
    /// config.type_overrides.insert(
    ///     ("app".into(), "domain/types".into(), "Opaque".into()),
    ///     "pub struct Opaque(pub i64);".parse().unwrap(),
    /// );
    /// ```
    pub type_overrides: HashMap<(String, String, String), TokenStream>,
}

/// Configuration and analysis state for one binding generation run.
#[derive(Debug)]
pub(crate) struct GenerationContext {
    pub out_entry_module: String,
    pub type_overrides: HashMap<(String, String, String), TokenStream>,
    pub(crate) unsupported_types: HashSet<(String, String, String)>,
}

impl From<GenerationConfig> for GenerationContext {
    fn from(config: GenerationConfig) -> Self {
        Self {
            out_entry_module: config.out_entry_module,
            type_overrides: config.type_overrides,
            unsupported_types: HashSet::new(),
        }
    }
}

impl Default for GenerationContext {
    fn default() -> Self {
        GenerationConfig::default().into()
    }
}

impl GenerationContext {
    pub(crate) fn find_unsupported_types(&mut self, packages: &[PackageRoot]) {
        self.unsupported_types.clear();
        loop {
            let mut newly_unsupported = Vec::new();
            for package in packages {
                for (module, definitions) in &package.modules {
                    for (name, definition) in &definitions.types {
                        let key = (package.name.clone(), module.clone(), name.clone());
                        if !self.type_overrides.contains_key(&key)
                            && !self.unsupported_types.contains(&key)
                            && definition.constructors.iter().any(|constructor| {
                                constructor.parameters.iter().any(|parameter| {
                                    generate_gleam_type_name(&parameter.gtype, self).is_none()
                                })
                            })
                        {
                            newly_unsupported.push(key);
                        }
                    }
                }
            }
            if newly_unsupported.is_empty() {
                break;
            }
            self.unsupported_types.extend(newly_unsupported);
        }
    }
}

impl Default for GenerationConfig {
    fn default() -> Self {
        GenerationConfig {
            out_entry_module: "gleam".to_string(),
            type_overrides: HashMap::from([
                (
                    ("gleam_stdlib".into(), "gleam/dict".into(), "Dict".into()),
                    quote::quote! { pub use gream::overrides::gleam_stdlib::Dict; },
                ),
                (
                    ("gleam_stdlib".into(), "gleam/set".into(), "Set".into()),
                    quote::quote! { pub use gream::overrides::gleam_stdlib::Set; },
                ),
                (
                    (
                        "gleam_stdlib".into(),
                        "gleam/dynamic/decode".into(),
                        "Decoder".into(),
                    ),
                    quote::quote! { pub use gream::overrides::gleam_stdlib::Decoder; },
                ),
            ]),
        }
    }
}
