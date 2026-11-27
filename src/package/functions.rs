use serde::Deserialize;

use crate::package::{GleamParameter, GleamType};

#[derive(Debug, Clone, Deserialize)]
pub struct ModuleFunction {
    pub parameters: Vec<GleamParameter>,
    #[serde(rename = "return")]
    pub greturn: GleamType,
}
