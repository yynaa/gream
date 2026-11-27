use std::{path::PathBuf, process::Command};

#[test]
fn generated_custom_types_compile_and_round_trip_with_gleam() {
    let package = crate::package::PackageRoot::read_from_json(include_str!(
        "../fixtures/custom-types/interface.json"
    ))
    .unwrap();
    let context = crate::generate::GenerationContext::from(crate::GenerationConfig::default());
    let generated = crate::generate::generate_code_from_package(package, &context);
    let builtin = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/builtins.rs");
    let source = format!("#[allow(unused)] pub mod gleam {{ include!({builtin:?}); {generated} }}");
    let generated_file = std::env::temp_dir().join(format!(
        "gream-custom-types-{}.rs",
        std::process::id()
    ));
    std::fs::write(&generated_file, source).unwrap();
    let manifest =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/custom-types/Cargo.toml");
    // A separate target directory avoids locking the parent cargo test build.
    let target = std::env::temp_dir().join("gream-custom-types-tests");
    let output = Command::new(env!("CARGO"))
        .env("GREAM_TEST_GENERATED", &generated_file)
        .args(["run", "--offline", "--quiet", "--manifest-path"])
        .arg(manifest)
        .arg("--target-dir")
        .arg(target)
        .output()
        .unwrap();
    std::fs::remove_file(generated_file).unwrap();
    assert!(
        output.status.success(),
        "generated code failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
