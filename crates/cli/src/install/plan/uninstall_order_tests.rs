use std::path::{Path, PathBuf};

use super::uninstall_order;
use crate::install::RecordEntry;

const RECORD: &str = "/h/.local/state/tensile/installed";

fn file(path: &str) -> RecordEntry {
    RecordEntry::File(PathBuf::from(path))
}

fn link(path: &str, target: &str) -> RecordEntry {
    RecordEntry::Link(PathBuf::from(path), PathBuf::from(target))
}

fn dir(path: &str) -> RecordEntry {
    RecordEntry::Dir(PathBuf::from(path))
}

#[test]
fn files_and_links_then_other_folders_then_the_record_then_its_folders() {
    let rows = [
        (
            vec![
                dir("/h/.local"),
                dir("/h/.local/state"),
                dir("/h/.local/state/tensile"),
                dir("/h/.local/bin"),
                file("/h/.local/bin/tensile"),
                dir("/h/.claude/skills/tensile"),
                link("/h/.local/bin/tn", "/h/.local/bin/tensile"),
                file("/h/.claude/skills/tensile/SKILL.md"),
            ],
            vec![
                file("/h/.local/bin/tensile"),
                link("/h/.local/bin/tn", "/h/.local/bin/tensile"),
                file("/h/.claude/skills/tensile/SKILL.md"),
                dir("/h/.claude/skills/tensile"),
                dir("/h/.local/bin"),
                file(RECORD),
            ],
            vec![dir("/h/.local/state/tensile"), dir("/h/.local/state"), dir("/h/.local")],
        ),
        (vec![file(RECORD), file("/h/a")], vec![file("/h/a"), file(RECORD)], vec![]),
        (
            vec![dir("/h/.local/sta"), dir("/h/.local/state/temp"), dir("/h/.local/state")],
            vec![dir("/h/.local/state/temp"), dir("/h/.local/sta"), file(RECORD)],
            vec![dir("/h/.local/state")],
        ),
        (
            vec![dir("/h/b"), link("/h/b/tn", "/x"), file("/h/b/a")],
            vec![link("/h/b/tn", "/x"), file("/h/b/a"), dir("/h/b"), file(RECORD)],
            vec![],
        ),
        (
            vec![dir("/h/b"), dir("/h/a"), dir("/h/a/x"), dir("/h/c")],
            vec![dir("/h/a/x"), dir("/h/b"), dir("/h/a"), dir("/h/c"), file(RECORD)],
            vec![],
        ),
        (
            vec![dir("/h/.local/state"), dir("/h"), dir("/h/.local")],
            vec![file(RECORD)],
            vec![dir("/h/.local/state"), dir("/h/.local"), dir("/h")],
        ),
        (vec![], vec![file(RECORD)], vec![]),
    ];
    for (entries, first, second) in rows {
        assert_eq!(uninstall_order(&entries, Path::new(RECORD)), (first, second), "{entries:?}");
    }
}
