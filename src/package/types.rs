use serde::Deserialize;

use crate::package::GleamParameter;

#[derive(Debug, Clone, Deserialize)]
pub struct ModuleType {
    pub parameters: u64,
    pub constructors: Vec<ModuleTypeConstructor>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModuleTypeConstructor {
    pub name: String,
    pub parameters: Vec<GleamParameter>,
}
