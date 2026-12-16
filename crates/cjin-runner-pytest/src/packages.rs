//! The Python packages under a pytest runner's roots.
use std::path::Path;

/// Every top-level Python package under `roots` (a folder holding `__init__.py` whose parent holds none), as (name,
/// folder relative to `top` with `/` separators), sorted by folder. Hidden folders, `__pycache__`, `node_modules`,
/// virtual environments and `target` are not searched.
pub fn packages(top: &Path, roots: &[String]) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut pending: Vec<String> = roots.iter().map(|r| r.trim_end_matches('/').to_string()).collect();
    pending.sort();
    pending.dedup();
    while let Some(folder) = pending.pop() {
        let path = top.join(&folder);
        let parent_is_package = Path::new(&folder).parent().is_some_and(|p| top.join(p).join("__init__.py").is_file());
        if path.join("__init__.py").is_file() && !parent_is_package {
            let name = folder.rsplit('/').next().unwrap_or(&folder).to_string();
            found.push((name, folder));
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&path) else { continue };
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            let skip = name.starts_with('.') || ["__pycache__", "node_modules", "target", "venv", "site-packages"].contains(&name.as_str())
                || entry.path().join("pyvenv.cfg").is_file();
            if !skip && entry.path().is_dir() {
                pending.push(if folder.is_empty() { name } else { format!("{folder}/{name}") });
            }
        }
    }
    found.sort_by(|a, b| a.1.cmp(&b.1));
    found.dedup();
    found
}
