//! A discovery's folder rows.

use crate::rows::{Evaluator, Row, LIST};
use std::path::Path;

/// A `list` row for `root` and every folder below it (hidden folders, `__pycache__` and `target` left out), so
/// a new test file anywhere under a discovery root re-lists the source.
pub fn list_rows(root: &str, evaluator: &Evaluator) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut pending = vec![root.trim_end_matches('/').to_string()];
    while let Some(rel) = pending.pop() {
        rows.push(evaluator.now(LIST, rel.clone()));
        let Ok(entries) = std::fs::read_dir(evaluator.top.join(&rel)) else { continue };
        for entry in entries.filter_map(|e| e.ok()) {
            let name = entry.file_name().to_string_lossy().into_owned();
            let skip = name.starts_with('.') || name == "__pycache__" || name == "target";
            if !skip && entry.path().is_dir() {
                pending.push(if rel.is_empty() || rel == "." { name } else { format!("{rel}/{name}") });
            }
        }
    }
    let _ = Path::new(root);
    rows
}
