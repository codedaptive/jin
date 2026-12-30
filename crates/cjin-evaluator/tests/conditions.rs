// codechi:test zut
use cjin_evaluator::{platform, watch::Changes, Evaluator};
use cjin_rows::{blob_id, Row, RowSource, WatchedChanges, DECL, LIST, STAT, WT};
use cjin_tree::CommitTree;
use std::time::SystemTime;

#[test]
fn worktree_cache_refreshes_and_preserves_kinds() {
    let tmp = tempfile::tempdir().unwrap();
    let eval = Evaluator::new(tmp.path());
    let path = tmp.path().join("x");
    assert_eq!(eval.now(WT, "x").hash, "-");
    std::fs::write(&path, "").unwrap();
    assert_eq!(eval.now(WT, "x").hash, "-");
    eval.forget();
    assert_eq!(eval.current(&Row::new(WT, "x", "old")), blob_id(b""));
    assert_eq!(eval.now(STAT, "x").hash, "f");
    assert_eq!(eval.now(DECL, "platform").hash, platform());
    assert_eq!(platform(), format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH));
}
#[test]
fn visible_listings_and_commit_states_override_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = ["dir/file".into()];
    let mut tree = CommitTree::from_paths(paths.iter());
    let expected = tree.list("dir", |_, _| false);
    tree.states.insert("dir/file".into(), "abc".into());
    let at = Evaluator::at_commit(tmp.path(), tree);
    assert_eq!(at.now(WT, "dir/file").hash, "abc");
    assert_eq!(at.now(LIST, "dir").hash, expected);
    std::fs::create_dir(tmp.path().join("dir")).unwrap();
    let live = Evaluator::with_visible(tmp.path(), CommitTree::from_paths(paths.iter()), &Default::default());
    assert_eq!(live.now(WT, "dir/file").hash, "-");
    assert_eq!(live.now(LIST, "dir").hash, expected);
}
#[test]
fn listing_skips_hidden_cache_and_target() {
    let tmp = tempfile::tempdir().unwrap();
    for d in ["src", "target", ".git", "__pycache__"] {
        std::fs::create_dir_all(tmp.path().join("root").join(d)).unwrap();
    }
    let rows = Evaluator::new(tmp.path()).list_rows("root");
    assert_eq!(rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["root", "root/src"]);
}
#[test]
fn skips_scratch_and_registers_missing_probes() {
    let cwd = std::env::current_dir().unwrap().canonicalize().unwrap();
    let path = cwd.join("absent-probe");
    let reads = [path.clone(), std::env::temp_dir().join("scratch")].into();
    let kinds = [(path, STAT)].into();
    let result = Evaluator::new(&cwd).rows_from_reads(&reads, &kinds, &Default::default(), &Default::default(), &Default::default());
    assert_eq!(result.rows, [Row::new(STAT, "absent-probe", "-")]);
    assert!(result.untracked.is_empty());
}
#[test]
fn watch_keeps_edits_and_notification_errors_across_snapshots() {
    use notify::{Config, EventHandler, PollWatcher, RecursiveMode, Watcher};
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let mut changes = Changes::new(&top).unwrap();
    let mut watch = PollWatcher::new(changes.clone(), Config::default().with_manual_polling()).unwrap();
    watch.watch(&top, RecursiveMode::Recursive).unwrap();
    let start = SystemTime::now();
    std::fs::write(top.join("changed"), "new").unwrap();
    watch.poll().unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let WatchedChanges { written, lost, .. } = changes.since(start);
        assert!(!lost);
        if written.contains("changed") {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "missing file event");
    }
    assert!(changes.since(start).written.contains("changed"));
    changes.handle_event(Err(notify::Error::generic("lost")));
    assert!(changes.since(start).lost);
    assert!(changes.since(start).lost);
}

#[test]
fn excludes_private_state_and_tools_but_not_neighbors() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let state = top.join("state");
    std::fs::create_dir_all(state.join("id/tools")).unwrap();
    std::fs::write(state.join("db"), "private").unwrap();
    std::fs::write(state.join("id/tools/bash"), "tool").unwrap();
    std::fs::write(top.join("neighbor"), "visible").unwrap();
    let eval = Evaluator::new(&top).excluding(state.clone());
    let reads = [state.join("db"), state.join("id/tools/bash"), top.join("state-other"), top.join("neighbor")].into();
    let result = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default(), &Default::default());
    assert_eq!(result.rows, [Row::new(WT, "state-other", "-")]);
    assert_eq!(result.untracked, ["neighbor"]);
    for root in [".", "", "./"] {
        assert_eq!(eval.list_rows(root).iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["."], "{root:?}");
    }
}

#[test]
fn temporary_worktree_keeps_tracked_inputs_but_skips_sibling_scratch() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    let input = repo.join("input");
    let scratch = tmp.path().join("scratch");
    std::fs::write(&input, "tracked").unwrap();
    std::fs::write(&scratch, "temporary").unwrap();
    let eval = Evaluator::new(&repo.canonicalize().unwrap());
    let result = eval.rows_from_reads(&[input, scratch].into(), &Default::default(), &Default::default(), &["input".into()].into(), &Default::default());
    assert_eq!(result.rows, [Row::new(WT, "input", blob_id(b"tracked"))]);
    assert!(result.untracked.is_empty());
}
#[test]
fn a_read_of_jin_ones_state_folder_is_neither_a_row_nor_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(repo.join(".jin")).unwrap();
    let ignore = repo.join(".jin/.gitignore");
    std::fs::write(&ignore, "*").unwrap();
    let result = Evaluator::new(&repo).rows_from_reads(&[ignore].into(), &Default::default(), &Default::default(), &Default::default(), &Default::default());
    assert!(result.rows.is_empty() && result.untracked.is_empty(), "{:?} {:?}", result.rows, result.untracked);
}
#[test]
fn a_rescan_inside_build_output_loses_nothing_but_one_in_sources_voids_the_proof() {
    use notify::event::{Event, EventKind, Flag};
    use notify::EventHandler;
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let rescan = |path: std::path::PathBuf| Event::new(EventKind::Other).add_path(path).set_flag(Flag::Rescan);
    let mut changes = Changes::new(&top).unwrap();
    let start = SystemTime::now();
    changes.handle_event(Ok(rescan(top.join("target/debug/deps"))));
    changes.handle_event(Ok(rescan(top.join(".git/objects"))));
    assert!(!changes.since(start).lost);
    changes.handle_event(Ok(rescan(top.join("target-x/release"))));
    assert!(changes.since(start).lost);
    let mut changes = Changes::new(&top).unwrap();
    changes.handle_event(Ok(rescan(top.join("src"))));
    assert!(changes.since(start).lost);
    let mut whole = Changes::new(&top).unwrap();
    whole.handle_event(Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan)));
    assert!(whole.since(start).lost);
}

#[test]
fn cache_names_must_match_a_whole_component_in_reads_and_events() {
    use notify::{event::Event, EventHandler, EventKind};
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let mut changes = Changes::new(&top).unwrap();
    let paths = ["__pycache__/a.pyc", ".pytest_cache/v/cache", "__pycache__notes", ".pytest_cache_data", "tool.pyc"];
    let reads = paths.map(|p| top.join(p));
    let start = SystemTime::now();
    for path in &reads {
        changes.handle_event(Ok(Event::new(EventKind::Any).add_path(path.clone())));
    }
    let visible = paths[2..].iter().map(|s| s.to_string()).collect();
    let result = Evaluator::new(&top).rows_from_reads(&reads.into(), &Default::default(), &Default::default(), &visible, &Default::default());
    let actual = changes.since(start);
    assert_eq!(actual.written, visible);
    assert!(!actual.lost);
    assert_eq!(result.rows.into_iter().map(|r| r.name).collect::<std::collections::BTreeSet<_>>(), visible);
}
