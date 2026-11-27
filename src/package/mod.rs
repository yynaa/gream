use serde::Deserialize;
use std::{collections::HashMap, io, path::PathBuf, process::Command};
use thiserror::Error;

pub mod functions;
pub mod types;

#[derive(Debug, Clone, Deserialize)]
pub struct PackageRoot {
    pub name: String,
    pub modules: HashMap<String, PackageModule>,
}

#[derive(Debug, Error)]
pub enum PackageRootError {
    #[error(transparent)]
    JSONError(#[from] serde_json::Error),

    #[error(transparent)]
    IOError(#[from] io::Error),

    #[error("export failed: {0}")]
    ExportFailed(String),
}

impl PackageRoot {
    pub fn read_from_json(s: &str) -> Result<PackageRoot, PackageRootError> {
        Ok(serde_json::from_str(s)?)
    }

    pub fn read_from_gleam_call(root: PathBuf) -> Result<PackageRoot, PackageRootError> {
        let output = Command::new("gleam")
            .args(["export", "package-interface"])
            .current_dir(root)
            .output()?;
        if !output.status.success() {
            return Err(PackageRootError::ExportFailed(
                String::from_utf8_lossy(&output.stderr).to_string(),
            ));
        }
        Self::read_from_json(&String::from_utf8_lossy(&output.stdout))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackageModule {
    pub types: HashMap<String, types::ModuleType>,
    pub functions: HashMap<String, functions::ModuleFunction>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GleamParameter {
    pub label: Option<String>,
    #[serde(rename = "type")]
    pub gtype: GleamType,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind")]
pub enum GleamType {
    #[serde(rename = "named")]
    Named(GleamTypeNamed),
    #[serde(rename = "tuple")]
    Tuple(GleamTypeTuple),
    #[serde(rename = "variable")]
    Variable(GleamTypeVariable),
    #[serde(rename = "fn")]
    Function(GleamTypeFunction),
}

#[derive(Debug, Clone, Deserialize)]
pub struct GleamTypeNamed {
    pub name: String,
    pub package: String,
    pub module: String,
    pub parameters: Vec<GleamType>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GleamTypeTuple {
    pub elements: Vec<GleamType>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GleamTypeVariable {
    pub id: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GleamTypeFunction {
    pub parameters: Vec<GleamType>,
    #[serde(rename = "return")]
    pub greturn: Box<GleamType>,
}
