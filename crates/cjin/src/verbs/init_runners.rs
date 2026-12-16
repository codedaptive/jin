//! The runner tables `cjin init` can detect for a new `jin.toml` (ruling 71).
use std::path::Path;

/// The `[[runner]]` tables for the build systems at the top of the repository `top`: a Cargo workspace or package
/// (`Cargo.toml`), a Python project (`pyproject.toml`, `setup.py`, `setup.cfg`, `pytest.ini` or `tox.ini`; its root
/// the top-level `tests` or `test` folder when there is one, else the top) and a Swift package (`Package.swift`).
pub(crate) fn detected(top: &Path) -> Vec<String> {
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
