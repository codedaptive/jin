// codechi:test zit
use cjin_evaluator::{watch::Changes, Evaluator};
use cjin_rows::{RowSource, LIST, WT};
use cjin_tree::CommitTree;
use notify::{event::{Event, EventKind}, EventHandler};
use std::collections::BTreeSet;

#[test]
fn tracked_build_output_is_a_worktree_row_but_untracked_build_output_is_ignored() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("target")).unwrap();
    for name in ["target/kept.txt", "target/built.bin"] {
        std::fs::write(top.join(name), "data").unwrap();
    }
    let reads = [top.join("target/kept.txt"), top.join("target/built.bin")].into();
    let tracked = ["target/kept.txt".to_string()].into();
    let read = Evaluator::new(&top).rows_from_reads(&reads, &Default::default(), &tracked, &Default::default());
    assert_eq!(read.rows.iter().map(|row| (row.kind.as_str(), row.name.as_str())).collect::<Vec<_>>(), [(WT, "target/kept.txt")]);
    assert!(read.untracked.is_empty());
}

#[test]
fn watch_reports_only_tracked_changes_in_build_output() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let cases = [
        ("target/kept.txt", true, true),
        ("target/built.bin", false, false),
        ("crates/a/target/fixture.txt", true, true),
        ("crates/a/target/debug/x", false, false),
        ("target-x/kept.txt", true, true),
        ("target-x/built.bin", false, true),
        ("Pkg/.build/keep.txt", true, true),
        ("Pkg/.build/other", false, false),
    ];
    let tracked: BTreeSet<String> = cases.iter().filter(|(_, tracked, _)| *tracked).map(|(path, _, _)| (*path).to_string()).collect();
    for (path, _, watched) in cases {
        let file = top.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "data").unwrap();
        let mut changes = Changes::new(&top).unwrap().tracking(&tracked);
        changes.handle_event(Ok(Event::new(EventKind::Any).add_path(file)));
        let expected: BTreeSet<String> = if watched { [path.to_string()].into() } else { BTreeSet::new() };
        assert_eq!(changes.take(), (expected, false), "{path}");
    }
}

#[test]
fn watch_without_tracking_reports_swift_build_output() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let path = "Pkg/.build/keep.txt";
    let file = top.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "data").unwrap();
    let mut changes = Changes::new(&top).unwrap();
    changes.handle_event(Ok(Event::new(EventKind::Any).add_path(file)));
    assert_eq!(changes.take(), ([path.to_string()].into(), false), "{path}");
}

#[test]
fn listing_walks_build_output_only_when_it_contains_tracked_files() {
    for (tracked_paths, expected, show_untracked) in [
        (vec!["root/target/fixture.txt"], vec!["root", "root/src", "root/target"], false),
        (vec!["root/target/fixture.txt"], vec!["root", "root/src", "root/target"], true),
        (vec![], vec!["root", "root/src"], false),
        (vec![], vec!["root", "root/src"], true),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        for dir in ["root/src", "root/target/debug"] {
            std::fs::create_dir_all(top.join(dir)).unwrap();
        }
        std::fs::write(top.join("root/target/fixture.txt"), "data").unwrap();
        std::fs::write(top.join("root/target/debug/built.bin"), "data").unwrap();
        let mut visible = vec!["root/target/fixture.txt".to_string()];
        if show_untracked {
            visible.push("root/target/debug/built.bin".to_string());
        }
        let tracked: BTreeSet<String> = tracked_paths.iter().map(|s| (*s).to_string()).collect();
        let eval = Evaluator::with_visible(&top, CommitTree::from_paths(visible.iter()), &tracked);
        let rows = eval.list_rows("root");
        assert!(rows.iter().all(|row| row.kind == LIST));
        let names: BTreeSet<_> = rows.iter().map(|row| row.name.as_str()).collect();
        assert!(!names.contains("root/target/debug"), "tracked: {tracked:?}, show_untracked: {show_untracked}");
        assert_eq!(names, expected.into_iter().collect(), "tracked: {tracked:?}, show_untracked: {show_untracked}");
    }
}
