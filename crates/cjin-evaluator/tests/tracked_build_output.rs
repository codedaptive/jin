// codechi:test zit
use cjin_evaluator::{watch::Changes, Evaluator};
use cjin_rows::{RowSource, LIST, WT};
use cjin_tree::CommitTree;
use notify::{event::{Event, EventKind}, EventHandler};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::SystemTime;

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
    let read = Evaluator::new(&top).rows_from_reads(&reads, &Default::default(), &Default::default(), &tracked, &Default::default());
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
        let start = SystemTime::now();
        std::fs::write(&file, "data").unwrap();
        let mut changes = Changes::new(&top).unwrap().tracking(&tracked);
        changes.handle_event(Ok(Event::new(EventKind::Any).add_path(file)));
        let expected: BTreeSet<String> = if watched { [path.to_string()].into() } else { BTreeSet::new() };
        let actual = changes.since(start);
        assert_eq!(actual.written, expected, "{path}");
        assert!(!actual.lost, "{path}");
    }
}

#[test]
fn watch_without_tracking_passes_over_untracked_swift_build_output() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let path = "Pkg/.build/keep.txt";
    let file = top.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let start = SystemTime::now();
    std::fs::write(&file, "data").unwrap();
    let mut changes = Changes::new(&top).unwrap();
    changes.handle_event(Ok(Event::new(EventKind::Any).add_path(file)));
    let actual = changes.since(start);
    assert_eq!(actual.written, BTreeSet::new(), "{path}");
    assert!(!actual.lost, "{path}");
}

#[test]
fn a_traced_listing_of_a_tracked_build_folder_stores_its_list_row() {
    for (case, tracked_paths, expected) in [
        ("tracked", vec!["target/fixture.txt"], vec![(LIST, "target")]),
        ("untracked", vec![], vec![]),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        std::fs::create_dir(top.join("target")).unwrap();
        std::fs::write(top.join("target/fixture.txt"), "data").unwrap();
        let tracked: BTreeSet<String> = tracked_paths.iter().map(|path| (*path).to_string()).collect();
        let reads = [top.join("target")].into();
        let kinds: BTreeMap<PathBuf, &'static str> = [(top.join("target"), LIST)].into();
        let eval = Evaluator::with_visible(&top, CommitTree::from_paths(tracked.iter()), &tracked);
        let rows = eval.rows_from_reads(&reads, &kinds, &Default::default(), &tracked, &Default::default()).rows;
        assert_eq!(rows.iter().map(|row| (row.kind.as_str(), row.name.as_str())).collect::<Vec<_>>(), expected, "{case}");
        if case == "tracked" {
            std::fs::write(top.join("target/added.txt"), "data").unwrap();
            let later: BTreeSet<String> = tracked.iter().cloned().chain(["target/added.txt".to_string()]).collect();
            let later_eval = Evaluator::with_visible(&top, CommitTree::from_paths(later.iter()), &later);
            assert_ne!(later_eval.current(&rows[0]), rows[0].hash, "{case}");
        }
    }
}

#[test]
fn listing_walks_build_output_only_when_it_contains_tracked_files() {
    for (tracked_paths, expected) in [
        (vec!["root/target/fixture.txt", "root/.build/fixture.txt"], vec!["root", "root/src", "root/target", "root/.build"]),
        (vec![], vec!["root", "root/src"]),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        for dir in ["root/src", "root/target/debug", "root/.build", "root/.cache"] {
            std::fs::create_dir_all(top.join(dir)).unwrap();
        }
        std::fs::write(top.join("root/target/fixture.txt"), "data").unwrap();
        std::fs::write(top.join("root/target/debug/built.bin"), "data").unwrap();
        std::fs::write(top.join("root/.build/fixture.txt"), "data").unwrap();
        std::fs::write(top.join("root/.cache/fixture.txt"), "data").unwrap();
        let tracked: BTreeSet<String> = tracked_paths.iter().map(|s| (*s).to_string()).collect();
        let eval = Evaluator::with_visible(&top, CommitTree::from_paths(tracked.iter()), &tracked);
        let rows = eval.list_rows("root");
        assert!(rows.iter().all(|row| row.kind == LIST));
        let names: BTreeSet<_> = rows.iter().map(|row| row.name.as_str()).collect();
        assert!(!names.contains("root/target/debug"), "tracked: {tracked:?}");
        assert!(!names.contains("root/.cache"), "tracked: {tracked:?}");
        assert_eq!(names, expected.into_iter().collect(), "tracked: {tracked:?}");
    }
}
