// codechi:test zut
use cjin_evaluator::{platform, watch::Changes, Evaluator};
use cjin_rows::{blob_id, Row, RowSource, DECL, LIST, STAT, WT};
use cjin_tree::CommitTree;
use std::time::Duration;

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
    let expected = tree.list("dir");
    tree.states.insert("dir/file".into(), "abc".into());
    let at = Evaluator::at_commit(tmp.path(), tree);
    assert_eq!(at.now(WT, "dir/file").hash, "abc");
    assert_eq!(at.now(LIST, "dir").hash, expected);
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
    let rows = Evaluator::new(tmp.path()).list_rows("root", Duration::from_secs(3600)).unwrap();
    assert_eq!(rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["root", "root/src"]);
}
fn a_folder_walk_past_its_limit_is_a_listing_timeout(limit: Duration, timed_out: bool) {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("root/a")).unwrap();
    let result = Evaluator::new(tmp.path()).list_rows("root", limit);
    if timed_out {
        let error = result.unwrap_err();
        assert!(error.starts_with("4:the folder walk of root was stopped at the 0 s deadline"), "{error}");
        assert!(error.contains("tool fault: listing-timeout; slower path: [limits] build = \"1m\" in jin.toml"), "{error}");
    } else {
        let rows = result.unwrap();
        assert_eq!(rows.iter().map(|row| row.name.as_str()).collect::<Vec<_>>(), ["root", "root/a"]);
    }
}

macro_rules! folder_walk_cases {
    ($($name:ident: $limit:expr, $timed_out:expr);* $(;)?) => {
        $(#[test] fn $name() { a_folder_walk_past_its_limit_is_a_listing_timeout($limit, $timed_out); })*
    };
}

folder_walk_cases! {
    folder_walk_limit_zero: Duration::ZERO, true;
    folder_walk_limit_sufficient: Duration::from_secs(3600), false;
}

#[test]
fn skips_scratch_and_registers_missing_probes() {
    let cwd = std::env::current_dir().unwrap().canonicalize().unwrap();
    let path = cwd.join("absent-probe");
    let reads = [path.clone(), std::env::temp_dir().join("scratch")].into();
    let kinds = [(path, STAT)].into();
    let result = Evaluator::new(&cwd).rows_from_reads(&reads, &kinds, &Default::default(), &Default::default());
    assert_eq!(result.rows, [Row::new(STAT, "absent-probe", "-")]);
    assert!(result.untracked.is_empty());
}
#[test]
fn watch_reports_an_edit_and_drains_it() {
    use notify::{Config, EventHandler, PollWatcher, RecursiveMode, Watcher};
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let mut changes = Changes::new(&top).unwrap();
    let mut watch = PollWatcher::new(changes.clone(), Config::default().with_manual_polling()).unwrap();
    watch.watch(&top, RecursiveMode::Recursive).unwrap();
    std::fs::write(top.join("changed"), "new").unwrap();
    watch.poll().unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let (paths, lost) = changes.take();
        assert!(!lost);
        if paths.contains("changed") {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "missing file event");
    }
    assert_eq!(changes.take(), (Default::default(), false));
    changes.handle_event(Err(notify::Error::generic("lost")));
    assert!(changes.take().1);
    assert!(changes.take().1);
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
    let result = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default());
    assert_eq!(result.rows, [Row::new(WT, "state-other", "-")]);
    assert_eq!(result.untracked, ["neighbor"]);
    assert_eq!(eval.list_rows(".", Duration::from_secs(3600)).unwrap().iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["."]);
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
    let result = eval.rows_from_reads(&[input, scratch].into(), &Default::default(), &["input".into()].into(), &Default::default());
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
    let result = Evaluator::new(&repo).rows_from_reads(&[ignore].into(), &Default::default(), &Default::default(), &Default::default());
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
    changes.handle_event(Ok(rescan(top.join("target/debug/deps"))));
    changes.handle_event(Ok(rescan(top.join("target-x/release"))));
    changes.handle_event(Ok(rescan(top.join(".git/objects"))));
    assert!(!changes.take().1);
    changes.handle_event(Ok(rescan(top.join("src"))));
    assert!(changes.take().1);
    let mut whole = Changes::new(&top).unwrap();
    whole.handle_event(Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan)));
    assert!(whole.take().1);
}

#[test]
fn cache_names_must_match_a_whole_component_in_reads_and_events() {
    use notify::{event::Event, EventHandler, EventKind};
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let mut changes = Changes::new(&top).unwrap();
    let paths = ["__pycache__/a.pyc", ".pytest_cache/v/cache", "__pycache__notes", ".pytest_cache_data", "tool.pyc"];
    let reads = paths.map(|p| top.join(p));
    for path in &reads {
        changes.handle_event(Ok(Event::new(EventKind::Any).add_path(path.clone())));
    }
    let visible = paths[2..].iter().map(|s| s.to_string()).collect();
    let result = Evaluator::new(&top).rows_from_reads(&reads.into(), &Default::default(), &visible, &Default::default());
    assert_eq!(changes.take(), (visible.clone(), false));
    assert_eq!(result.rows.into_iter().map(|r| r.name).collect::<std::collections::BTreeSet<_>>(), visible);
}
