//! The Python packages of a repository.
use std::collections::BTreeSet;

/// Every top-level Python package among `files` (the repository's files, relative to its top with `/` separators):
/// a folder holding `__init__.py` whose parent holds none, as (name, folder), sorted by folder, wherever the tests
/// are (a `src/` layout, a package beside a `tests/` folder). A test folder (`tests`, `test`) is no build unit, nor
/// anything inside it; hidden folders, `__pycache__`, `node_modules`, virtual environments, `site-packages` and
/// `target` are passed over.
pub fn packages(files: &[String]) -> Vec<(String, String)> {
    let skipped = |folder: &str| folder.split('/').any(|part| {
        part.starts_with('.') || ["__pycache__", "node_modules", "target", "venv", "site-packages", "tests", "test"].contains(&part)
    });
    let marked: BTreeSet<&str> = files.iter().filter_map(|f| f.strip_suffix("/__init__.py")).filter(|folder| !skipped(folder)).collect();
    let mut found: Vec<(String, String)> = marked.iter()
        .filter(|folder| folder.rsplit_once('/').is_none_or(|(parent, _)| !marked.contains(parent)))
        .map(|folder| (folder.rsplit('/').next().unwrap_or(folder).to_string(), folder.to_string()))
        .collect();
    found.sort_by(|a, b| a.1.cmp(&b.1));
    found
}
