use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=GREAM_TEST_GENERATED");
    let source = env::var_os("GREAM_TEST_GENERATED")
        .expect("run this fixture through the library tests");
    println!(
        "cargo:rerun-if-changed={}",
        PathBuf::from(&source).display()
    );
    fs::copy(
        source,
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("custom.rs"),
    )
    .unwrap();
    println!("cargo:rerun-if-changed=functions.mjs");
    fs::copy(
        "functions.mjs",
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("bundled.mjs"),
    )
    .unwrap();
}
