use crate::package_name::package_name;
use cjin_rows::Row;
use std::{fs, path::Path};

pub(crate) fn kept_reads(state: &Path, root: &str) -> Option<Vec<Row>> {
    let file = state.join("swift").join("listed").join(format!("{}.json", package_name(root)));
    let saved: Vec<[String; 3]> = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    Some(saved.into_iter().map(|[kind, name, hash]| Row { kind, name, hash }).collect())
}
