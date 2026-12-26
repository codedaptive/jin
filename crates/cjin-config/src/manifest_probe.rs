use read_regular::{PathKind, look};
use std::path::Path;

pub(crate) fn manifest_probe(top: &Path) -> (Vec<String>, String) {
    let mut tables = Vec::new();
    let mut unclaimed = String::new();
    for (name, kind, manifests) in [
        ("rs", "cargo", &["Cargo.toml"][..]),
        ("py", "pytest", &["pyproject.toml", "setup.py", "setup.cfg", "pytest.ini", "tox.ini"][..]),
        ("swift", "swift", &["Package.swift"][..]),
    ] {
        let (present, notes) = manifest_notes(top, manifests);
        if !present {
            unclaimed.push_str(&notes);
            continue;
        }
        let root = if kind == "pytest" {
            ["tests", "test"].into_iter().find(|d| look(&top.join(d)) == PathKind::Directory).unwrap_or(".")
        } else {
            "."
        };
        tables.push(format!("{notes}[[runner]]\nname = \"{name}\"\nkind = \"{kind}\"\nroots = [\"{root}\"]"));
    }
    (tables, unclaimed)
}

fn manifest_notes(top: &Path, names: &[&str]) -> (bool, String) {
    let mut present = false;
    let mut notes = String::new();
    for name in names {
        let kind = look(&top.join(name));
        present |= matches!(kind, PathKind::Regular { .. } | PathKind::Unreadable);
        if matches!(kind, PathKind::Regular { readable: false } | PathKind::Unreadable | PathKind::Special) {
            notes.push_str(&format!("# {name} is unreadable: Jin may not read it.\n"));
        }
    }
    (present, notes)
}

#[cfg(all(test, unix))]
#[path = "manifest_probe_tests.rs"]
mod manifest_probe_tests;
