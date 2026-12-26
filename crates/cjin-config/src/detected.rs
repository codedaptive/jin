use read_regular::PathKind;
use std::path::Path;

pub fn detected_runners(top: &Path) -> Vec<String> {
    let mut tables = Vec::new();
    if let Some(notes) = manifest_notes(top, &["Cargo.toml"]) {
        tables.push(format!("{notes}[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]"));
    }
    if let Some(notes) = manifest_notes(top, &["pyproject.toml", "setup.py", "setup.cfg", "pytest.ini", "tox.ini"]) {
        let root = ["tests", "test"]
            .into_iter()
            .find(|d| read_regular::look(&top.join(d)) == PathKind::Directory)
            .unwrap_or(".");
        tables.push(format!("{notes}[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"{root}\"]"));
    }
    if let Some(notes) = manifest_notes(top, &["Package.swift"]) {
        tables.push(format!("{notes}[[runner]]\nname = \"swift\"\nkind = \"swift\"\nroots = [\".\"]"));
    }
    tables
}

fn manifest_notes(top: &Path, names: &[&str]) -> Option<String> {
    let mut present = false;
    let mut notes = String::new();
    for name in names {
        match read_regular::look(&top.join(name)) {
            PathKind::Regular { readable: true } => {}
            PathKind::Regular { readable: false } | PathKind::Unreadable => {
                notes.push_str(&format!("# {name} is unreadable: Jin may not read it.\n"));
            }
            PathKind::Directory | PathKind::Special | PathKind::Absent => continue,
        }
        present = true;
    }
    present.then_some(notes)
}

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
