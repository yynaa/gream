use std::collections::{BTreeMap, HashMap};

use crate::package::PackageModule;

pub struct ModuleTree {
    pub module: Option<(String, PackageModule)>,
    pub children: BTreeMap<String, ModuleTree>,
}

impl Default for ModuleTree {
    fn default() -> Self {
        Self {
            module: None,
            children: BTreeMap::new(),
        }
    }
}

impl ModuleTree {
    pub fn from_definitions(defs: HashMap<String, PackageModule>) -> ModuleTree {
        let mut root = Self::default();
        for (path, value) in defs {
            let mut node = &mut root;
            for segment in path.split("/").filter(|s| !s.is_empty()) {
                node = node.children.entry(segment.to_string()).or_default();
            }
            node.module = Some((path, value));
        }
        root
    }
}
