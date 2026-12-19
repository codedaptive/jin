// codechi:test zut
use super::carried;
use cjin_rows::{Row, OUT, WT};

#[test]
fn carried_selects_declared_outside_files_and_ancestor_folders() {
    let folder = Row::new(OUT, "/outside", "names");
    let nested = Row::new(OUT, "/outside/deep", "nested names");
    let file = Row::new(OUT, "/outside/deep/model.bin", "before");
    let other = Row::new(OUT, "/elsewhere", "other names");
    let outside = vec![file.clone(), other.clone(), nested.clone(), folder.clone()];
    for (label, snapshot, reads, expected) in [
        ("file", vec![file.clone()], vec![Row::new(OUT, &file.name, "after")], vec![file.clone()]),
        ("folder", vec![folder.clone()], vec![Row::new(OUT, "/outside/model.bin", "read")], vec![folder.clone()]),
        ("unread folder", vec![folder.clone()], vec![Row::new(OUT, "/elsewhere/model.bin", "read")], vec![]),
        ("worktree", vec![file.clone()], vec![Row::new(WT, &file.name, "read")], vec![]),
        ("undeclared", vec![file.clone()], vec![Row::new(OUT, "/unrelated/model.bin", "read")], vec![]),
        ("nested and deduplicated", outside.clone(), vec![file.clone(), file.clone()],
            vec![folder.clone(), nested.clone(), file.clone()]),
        ("empty", vec![], vec![file.clone()], vec![]),
        ("component boundary", vec![folder.clone()], vec![Row::new(OUT, "/outside-other/file", "read")], vec![]),
    ] {
        assert_eq!(carried(&snapshot, &reads), expected, "{label}");
    }
}
