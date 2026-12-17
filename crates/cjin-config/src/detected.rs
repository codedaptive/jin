//! The runner tables a new `jin.toml` can start from (ruling 71), and the template a refusal shows.
use std::path::Path;

/// The `[[runner]]` tables for the build systems at the top of the repository `top`: a Cargo workspace or package
/// (`Cargo.toml`), a Python project (`pyproject.toml`, `setup.py`, `setup.cfg`, `pytest.ini` or `tox.ini`; its root
/// the top-level `tests` or `test` folder when there is one, else the top) and a Swift package (`Package.swift`).
pub fn detected_runners(top: &Path) -> Vec<String> {
    let has = |file: &str| top.join(file).is_file();
    let mut tables = Vec::new();
    if has("Cargo.toml") {
        tables.push("[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]".to_string());
    }
    if ["pyproject.toml", "setup.py", "setup.cfg", "pytest.ini", "tox.ini"].iter().any(|f| has(f)) {
        let root = ["tests", "test"].into_iter().find(|d| top.join(d).is_dir()).unwrap_or(".");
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
