use crate::package_name::package_name;
use cjin_rows::Row;
use serde_json::json;
use std::{fs, path::Path};

pub(crate) fn keep_reads(state: &Path, root: &str, rows: &[Row]) {
    let folder = state.join("swift").join("listed");
    let file = folder.join(format!("{}.json", package_name(root)));
    let saved = serde_json::Value::Array(rows.iter().map(|row| json!([row.kind, row.name, row.hash])).collect());
    let _ = fs::create_dir_all(folder).and_then(|_| fs::write(file, saved.to_string()));
}
