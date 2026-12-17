//! The Python packages of a repository.
use std::collections::BTreeSet;

/// Every top-level Python package among `files` (the repository's files, relative to its top with `/` separators),
/// as (name, folder), sorted by folder, wherever the tests are (a `src/` layout, a package beside a `tests/` folder):
/// a regular package, a folder holding `__init__.py` whose parent holds none; and a namespace package, a folder with no
/// `__init__.py` that holds Python code, either directly in a `src/` folder (or at the top of one) or at the
/// repository's top holding modules that lie in no regular package, at any depth (`acme/billing/core.py` with no
/// `__init__.py` on the way is namespace package `acme`). The regular packages inside a namespace package are its parts, not
/// packages of their own. A test folder (`tests`, `test`) is no build unit, nor anything inside it; hidden folders,
/// `__pycache__`, `node_modules`, virtual environments, `site-packages`, `target`, `docs` and `scripts` are passed over.
pub fn packages(files: &[String]) -> Vec<(String, String)> {
    let skipped = |folder: &str| folder.split('/').any(|part| {
        part.starts_with('.') || ["__pycache__", "node_modules", "target", "venv", "site-packages", "tests", "test", "docs", "scripts"].contains(&part)
    });
    let python: Vec<&str> = files.iter().map(String::as_str).filter(|f| f.ends_with(".py") && !skipped(f.rsplit_once('/').map_or("", |(d, _)| d))).collect();
    let marked: BTreeSet<&str> = python.iter().filter_map(|f| f.strip_suffix("/__init__.py")).collect();
    let mut namespaces: BTreeSet<&str> = BTreeSet::new();
    for file in &python {
        let parts: Vec<&str> = file.split('/').collect();
        if let Some(at) = parts.iter().position(|part| *part == "src").filter(|at| parts.len() > at + 2) {
            let folder_end = parts[..=at + 1].iter().map(|p| p.len() + 1).sum::<usize>() - 1;
            let folder = &file[..folder_end];
            if !marked.contains(folder) && !marked.iter().any(|m| folder.starts_with(&format!("{m}/"))) {
                namespaces.insert(folder);
            }
        } else if parts.len() >= 2 && parts[0] != "src" && !marked.iter().any(|m| file.starts_with(&format!("{m}/"))) {
            namespaces.insert(&file[..parts[0].len()]);
        }
    }
    let inside = |folder: &str, outer: &str| folder.starts_with(&format!("{outer}/"));
    let mut found: Vec<(String, String)> = marked.iter()
        .filter(|folder| folder.rsplit_once('/').is_none_or(|(parent, _)| !marked.contains(parent)))
        .filter(|folder| !namespaces.iter().any(|ns| inside(folder, ns)))
        .chain(namespaces.iter())
        .map(|folder| (folder.rsplit('/').next().unwrap_or(folder).to_string(), folder.to_string()))
        .collect();
    found.sort_by(|a, b| a.1.cmp(&b.1));
    found.dedup_by(|a, b| a.1 == b.1);
    found
}
