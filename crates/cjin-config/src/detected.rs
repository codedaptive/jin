use read_regular::PathKind;
use std::path::Path;

pub fn detected_runners(top: &Path) -> Vec<String> {
    let has = |file: &str| matches!(read_regular::look(&top.join(file)), PathKind::Regular | PathKind::Unreadable);
    let mut tables = Vec::new();
    if has("Cargo.toml") {
        tables.push("[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]".to_string());
    }
    if ["pyproject.toml", "setup.py", "setup.cfg", "pytest.ini", "tox.ini"].iter().any(|f| has(f)) {
        let root = ["tests", "test"]
            .into_iter()
            .find(|d| read_regular::look(&top.join(d)) == PathKind::Directory)
            .unwrap_or(".");
        tables.push(format!("[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"{root}\"]"));
    }
    if has("Package.swift") {
        tables.push("[[runner]]\nname = \"swift\"\nkind = \"swift\"\nroots = [\".\"]".to_string());
    }
    tables
}

/// A `jin.toml` to start from for the repository at `top`: the levels line and the runner tables `detected_runners`
/// finds; with none, one table of each kind to keep or delete, each root the top (`.`) to be narrowed by hand.
pub fn template_for(top: &Path) -> String {
    let mut tables = detected_runners(top);
    if tables.is_empty() {
        tables = ["rs\"\nkind = \"cargo", "py\"\nkind = \"pytest", "swift\"\nkind = \"swift"].iter()
            .map(|kind| format!("[[runner]]\nname = \"{kind}\"\nroots = [\".\"]")).collect();
        return format!("{}\n\n# Keep the runners this repository uses; a root is a folder the runner lists tests in.\n{}",
            super::LEVELS_LINE, tables.join("\n\n"));
    }
    format!("{}\n\n{}", super::LEVELS_LINE, tables.join("\n\n"))
}

#[cfg(all(test, unix))]
#[path = "detected_tests.rs"]
mod detected_tests;
