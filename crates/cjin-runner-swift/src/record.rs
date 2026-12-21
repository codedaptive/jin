use crate::Built;
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub commit: String,
    pub manifest: String,
    pub resolved: String,
    pub products: BTreeMap<String, Vec<String>>,
    pub targets: BTreeMap<String, Built>,
}

impl Record {
    pub fn to_json(&self) -> String {
        let targets: BTreeMap<_, _> = self.targets.iter().map(|(name, built)| {
            (name, json!({"module": built.module, "files": built.files}))
        }).collect();
        json!({"commit": self.commit, "manifest": self.manifest, "resolved": self.resolved, "products": self.products, "targets": targets}).to_string()
    }

    pub fn from_json(text: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        let mut targets = BTreeMap::new();
        for (name, built) in value["targets"].as_object()? {
            targets.insert(name.clone(), Built {
                module: built["module"].as_str()?.into(),
                files: serde_json::from_value(built["files"].clone()).ok()?,
            });
        }
        let products = match value.get("products") {
            Some(products) => serde_json::from_value(products.clone()).ok()?,
            None => BTreeMap::new(),
        };
        Some(Self {
            products,
            commit: value["commit"].as_str()?.into(), manifest: value["manifest"].as_str()?.into(),
            resolved: value["resolved"].as_str()?.into(), targets,
        })
    }
}

#[cfg(test)]
#[path = "record_tests.rs"]
mod tests;
