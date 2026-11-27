//! Generate Rust bindings for Gleam packages and run their bundled JavaScript.
//!
//! Call [`build_gleam_interface`] from `build.rs`, include the generated bindings
//! with [`include_generated!`], and initialize a [`Runtime`] with [`include_bundle!`].

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

use prettyplease::unparse;
use quote::{format_ident, quote};
use syn::{File, parse2};

use crate::{
    bundler::bundler,
    generate::{GenerationContext, generate_code_from_package},
    project::packages_from_project,
};

pub(crate) mod bundler;
pub(crate) mod generate;
/// Rust implementations used to override generated Gleam types.
pub mod overrides;
pub(crate) mod package;
pub(crate) mod project;
pub(crate) mod runtime;

pub use generate::GenerationConfig;
pub use runtime::{Runtime, RuntimeError};

/// Includes a generated Rust file from `OUT_DIR`, using its name without `.rs`.
///
/// The name must be a string literal matching [`GenerationConfig::out_entry_module`]
/// passed to [`build_gleam_interface`] in the calling crate's `build.rs`.
/// The generated file defines the module, so invoke this macro at module scope.
/// A missing `OUT_DIR` or generated file causes a compile error.
///
/// ```ignore
/// gream::include_generated!("gleam");
/// ```
#[macro_export]
macro_rules! include_generated {
    ($name:literal) => {
        include!(concat!(env!("OUT_DIR"), "/", $name, ".rs"));
    };
}

/// Includes `OUT_DIR/bundled.mjs` as a `&'static str`.
///
/// Reads the bundle produced by [`build_gleam_interface`] in the calling crate's
/// `build.rs`. Pass the resulting string to [`Runtime::new`]. A missing `OUT_DIR`
/// or bundle causes a compile error.
///
/// ```ignore
/// let runtime = gream::Runtime::new(gream::include_bundle!())?;
/// ```
#[macro_export]
macro_rules! include_bundle {
    () => {
        include_str!(concat!(env!("OUT_DIR"), "/bundled.mjs"))
    };
}

#[cfg(test)]
mod builtins;
#[cfg(test)]
#[path = "../tests/unit/builtins.rs"]
mod builtins_tests;
#[cfg(test)]
#[path = "../tests/unit/generated_custom_types.rs"]
mod generated_custom_types_tests;

const BUILTINS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/builtins.rs");

/// Generates Rust bindings and a JavaScript bundle for a Gleam project.
///
/// Call this from a Cargo build script. `gleam_root` is the Gleam project directory;
/// `libs` lists additional dependency package names under `build/packages` for
/// which to generate bindings. The root package is always included.
/// `config` controls the output module name and type overrides.
///
/// Requires `gleam` and `esbuild` on `PATH` and a Gleam project configured for
/// the JavaScript target. Runs `gleam build` in `gleam_root` before exporting
/// package interfaces and bundling. Writes bundle files under the project's `build`
/// directory, then writes `bundled.mjs` and `<out_entry_module>.rs` to `OUT_DIR`.
/// Emits Cargo instructions to rerun when the tracked Gleam inputs change.
/// Use [`include_generated!`] and [`include_bundle!`] to include the outputs.
///
/// # Panics
///
/// Panics if `OUT_DIR` is unset, the Gleam build, package interface export, or bundling fails,
/// files cannot be read or written, or generated Rust cannot be parsed.
/// The output module name must be a valid Rust identifier.
///
/// # Examples
///
/// ```no_run
/// // build.rs
/// gream::build_gleam_interface(
///     "gleam".into(),
///     &["gleam_stdlib"],
///     gream::GenerationConfig::default(),
/// );
/// ```
pub fn build_gleam_interface(gleam_root: PathBuf, libs: &[&str], config: GenerationConfig) {
    println!("cargo:rerun-if-changed={}", BUILTINS);
    for input in ["src", "gleam.toml", "manifest.toml", "build/dev/javascript"] {
        println!(
            "cargo:rerun-if-changed={}",
            gleam_root.join(input).display()
        );
    }

    let output = Command::new("gleam")
        .arg("build")
        .current_dir(&gleam_root)
        .output()
        .expect("failed to run gleam build");
    assert!(
        output.status.success(),
        "gleam build failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );

    let packages = packages_from_project(gleam_root.clone(), libs).unwrap();
    let bundled = bundler(&packages, gleam_root).unwrap();
    let out_path = Path::new(&env::var("OUT_DIR").unwrap()).join("bundled.mjs");
    fs::write(&out_path, bundled).expect("failed to write bundled.mjs");

    let mut context = GenerationContext::from(config);
    context.find_unsupported_types(&packages);
    let global_ident = format_ident!("{}", context.out_entry_module);
    let mut code = quote! {};
    for package in packages {
        let package_code = generate_code_from_package(package, &context);
        code.extend(package_code);
    }

    let total = quote! {
        #[allow(unused)]
        pub mod #global_ident {
            include!(#BUILTINS);

            #code
        }
    };
    let file: File = parse2(total).unwrap();
    let file_code = unparse(&file);
    let out_path =
        Path::new(&env::var("OUT_DIR").unwrap()).join(format!("{}.rs", context.out_entry_module));
    fs::write(&out_path, file_code).expect("failed to write generated .rs");
}
