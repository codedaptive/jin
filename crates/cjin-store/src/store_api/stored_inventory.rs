use cjin_rows::Row;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Eq)]
pub struct StoredInventory {
    pub key: String,
    pub rows: Vec<Row>,
    pub tests: Vec<String>,
    pub ignored: Vec<String>,
    pub needs_features: Option<BTreeMap<String, String>>,
    pub failure: Option<String>,
    pub test_files: Vec<(String, String)>,
}
