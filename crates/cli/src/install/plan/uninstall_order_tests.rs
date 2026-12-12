use std::path::{Path, PathBuf};

use super::uninstall_order;
use crate::install::RecordEntry;

const RECORD: &str = "/h/.local/state/ccjin/installed";

fn file(path: &str) -> RecordEntry {
    RecordEntry::File(PathBuf::from(path))
}

fn dir(path: &str) -> RecordEntry {
    RecordEntry::Dir(PathBuf::from(path))
}

#[test]
fn files_then_other_folders_then_the_record_then_its_folders() {
    let rows = [
        (
            vec![dir("/home/.cursor/skills/ccjin"), file("/home/.cursor/skills/ccjin/SKILL.md")],
            vec![file("/home/.cursor/skills/ccjin/SKILL.md"), dir("/home/.cursor/skills/ccjin"), file(RECORD)],
            vec![],
        ),
        (
            vec![
                dir("/h/.local"),
                dir("/h/.local/state"),
                dir("/h/.local/state/ccjin"),
                dir("/h/.local/bin"),
                file("/h/.local/bin/ccjin"),
                dir("/h/.claude/skills/ccjin"),
                file("/h/.claude/skills/ccjin/SKILL.md"),
            ],
            vec![
                file("/h/.local/bin/ccjin"),
                file("/h/.claude/skills/ccjin/SKILL.md"),
                dir("/h/.claude/skills/ccjin"),
                dir("/h/.local/bin"),
                file(RECORD),
            ],
            vec![dir("/h/.local/state/ccjin"), dir("/h/.local/state"), dir("/h/.local")],
        ),
        (vec![file(RECORD), file("/h/a")], vec![file("/h/a"), file(RECORD)], vec![]),
        (
            vec![dir("/h/.local/sta"), dir("/h/.local/state/temp"), dir("/h/.local/state")],
            vec![dir("/h/.local/state/temp"), dir("/h/.local/sta"), file(RECORD)],
            vec![dir("/h/.local/state")],
        ),
        (vec![dir("/h/b"), file("/h/b/a")], vec![file("/h/b/a"), dir("/h/b"), file(RECORD)], vec![]),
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
