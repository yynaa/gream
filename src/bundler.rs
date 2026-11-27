use std::{
    fs::read_to_string,
    io::{self},
    path::PathBuf,
    process::Command,
};

use thiserror::Error;

use crate::package::PackageRoot;

pub struct BundleLine {
    pub file: PathBuf,
    pub export: String,
}

impl BundleLine {
    pub fn to_mjs(&self) -> String {
        format!(
            "export * as {} from \"{}\";",
            self.export,
            self.file.display()
        )
    }

    pub fn from_package_root(package_root: &PackageRoot) -> Vec<Self> {
        let mut lines = vec![];

        for (module_name, _) in &package_root.modules {
            let file = PathBuf::from(format!(
                "./dev/javascript/{}/{}.mjs",
                package_root.name, module_name
            ));

            let export = format!("{}__{}", package_root.name, module_name.replace("/", "_"));

            lines.push(BundleLine { file, export });
        }

        lines
    }

    pub fn from_packages(packages: &Vec<PackageRoot>) -> Vec<Self> {
        let mut lines = vec![];

        for package in packages {
            lines.extend(Self::from_package_root(package));
        }

        lines
    }
}

#[derive(Debug, Error)]
pub enum BundlerError {
    #[error(transparent)]
    IOError(#[from] io::Error),

    #[error("bundle failed: {0}")]
    BundleFailed(String),
}

pub fn bundler(packages: &Vec<PackageRoot>, gleam_root: PathBuf) -> Result<String, BundlerError> {
    let mut bundle = BundleLine::from_packages(&packages)
        .iter()
        .map(|b| b.to_mjs())
        .collect::<Vec<String>>()
        .join("\n");
    bundle
        .push_str("\nexport * as gream__builtins from \"./dev/javascript/prelude.mjs\";\n");

    let mut bundle_dir = gleam_root.clone();
    bundle_dir.push("build/bundle.mjs");
    let mut out_dir = gleam_root.clone();
    out_dir.push("build/bundled.mjs");

    std::fs::write(&bundle_dir, bundle)?;

    let output = Command::new("esbuild")
        .args([
            &bundle_dir.display().to_string(),
            "--bundle",
            "--format=esm",
            &format!("--outfile={}", out_dir.display()),
        ])
        .output()?;

    if !output.status.success() {
        return Err(BundlerError::BundleFailed(
            String::from_utf8_lossy(&output.stderr).to_string(),
        ));
    }

    let bundled = read_to_string(out_dir)?;

    Ok(bundled)
}
