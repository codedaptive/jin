// codechi:test zit
use cjin_evaluator::{watch::Changes, Evaluator};
use cjin_rows::{Row, RowSource, RunEvidence, WatchedChanges, LIST, OUT, STAT, WT};
use notify::{
    event::{CreateKind, DataChange, MetadataKind, ModifyKind},
    Event, EventHandler, EventKind,
};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn settle(path: &Path) {
    let modified = std::fs::metadata(path).unwrap().modified().unwrap();
    let deadline = modified + cjin_rows::change_margin(modified);
    while SystemTime::now() <= deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn make_folders_with_files(top: &Path, names: &[&str]) {
    for name in names {
        let folder = top.join(name);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("cache"), "data").unwrap();
    }
}

#[test]
fn a_tool_cache_written_in_a_folder_leaves_its_folder_rows_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("src")).unwrap();
    let evaluator = Evaluator::new(&top);
    let rows = [
        ("root listing", evaluator.now(LIST, ".")),
        ("src listing", evaluator.now(LIST, "src")),
        ("src stat", evaluator.now(STAT, "src")),
        ("src worktree", evaluator.now(WT, "src")),
    ];
    settle(&top.join("src"));
    let started = SystemTime::now();
    let caches = [".pytest_cache", "__pycache__", "src/__pycache__", "src/.pytest_cache"];
    make_folders_with_files(&top, &caches);
    let evidence = RunEvidence { created: caches.map(|name| top.join(name)).into(), ..Default::default() };
    let failures: Vec<_> = rows.into_iter().filter_map(|(case, row)| {
        evaluator.changed_since(&[row], started, Some(&evidence)).map(|actual| (case, actual))
    }).collect();
    assert!(failures.is_empty(), "folder rows reported changed: {failures:?}");
}

#[test]
fn changed_since_judges_a_look_or_open_folder_row_by_kind() {
    let mut failures = Vec::new();
    for kind in [WT, STAT] {
        for hash in ["d", "names:x", "unreadable:names:"] {
            let tmp = tempfile::tempdir().unwrap();
            let folder = tmp.path().join("src");
            std::fs::create_dir(&folder).unwrap();
            let evaluator = Evaluator::new(tmp.path());
            if hash == "d" {
                let listing = evaluator.now(LIST, "src").hash;
                let actual = evaluator.now(kind, "src").hash;
                assert_eq!(actual, "d", "{kind}");
                assert_ne!(actual, listing, "{kind}");
            }
            let row = Row::new(kind, "src", hash);
            let started = SystemTime::now();
            std::fs::write(folder.join("new.rs"), "new").unwrap();
            let while_folder = evaluator.changed_since(std::slice::from_ref(&row), started, None);
            std::fs::remove_file(folder.join("new.rs")).unwrap();
            std::fs::remove_dir(&folder).unwrap();
            std::fs::write(&folder, "file").unwrap();
            let while_file = evaluator.changed_since(&[row], started, None);
            if (while_folder.clone(), while_file.clone()) != (None, Some("src".into())) {
                failures.push((kind, hash, while_folder, while_file));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn committed_folder_kind_rows_are_directory_and_listing_has_names() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let tree = cjin_tree::CommitTree {
        states: [("src", "d"), ("src/a.rs", "blob"), ("src/__pycache__", "d")]
            .map(|(path, state)| (path.into(), state.into())).into(),
        members: [("src".into(), ["a.rs".into(), "__pycache__".into()].into())].into(),
    };
    let evaluator = Evaluator::at_commit(&top, tree);
    let listing = evaluator.now(LIST, "src").hash;
    let actual = [STAT, WT].map(|kind| {
        let hash = evaluator.now(kind, "src").hash;
        (kind, hash == "d", hash == listing)
    });
    assert!(listing.starts_with("names:"), "listing: {listing}");
    assert_eq!(actual, [(STAT, true, false), (WT, true, false)]);
}

#[cfg(unix)]
#[test]
fn unlistable_folder_during_the_whole_run_keeps_the_run() {
    use std::os::unix::fs::PermissionsExt;

    let mut failures = Vec::new();
    for (case, becomes_listable) in [
        ("unlistable throughout", false),
        ("listable during run", true),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        let folder = top.join("src");
        std::fs::create_dir(&folder).unwrap();
        let evaluator = Evaluator::new(&top);
        let permissions = std::fs::metadata(&folder).unwrap().permissions();
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o000)).unwrap();
        settle(&folder);
        let unlistable = std::fs::read_dir(&folder).is_err();
        let stat_row = evaluator.now(STAT, "src");
        let wt_row = evaluator.now(WT, "src");
        let started = SystemTime::now();
        let stat_changed = evaluator.changed_since(&[stat_row.clone()], started, None);
        if becomes_listable {
            std::fs::set_permissions(&folder, permissions.clone()).unwrap();
            evaluator.forget();
        }
        let wt_changed = evaluator.changed_since(&[wt_row.clone()], started, None);
        std::fs::set_permissions(&folder, permissions).unwrap();
        let actual = (unlistable, stat_row.hash, wt_row.hash, stat_changed, wt_changed);
        let expected = (true, "d".to_owned(), "d".to_owned(), None, None);
        if actual != expected {
            failures.push((case, actual, expected));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn an_untracked_folder_read_is_a_row_not_an_untracked_file() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("src")).unwrap();
    let evaluator = Evaluator::new(&top);
    let result = evaluator.rows_from_reads(&[top.join("src")].into(), &Default::default(),
        &Default::default(), &Default::default(), &Default::default());
    assert_eq!(result.rows, [evaluator.now(WT, "src")]);
    assert!(result.untracked.is_empty(), "untracked: {:?}", result.untracked);
}

#[test]
fn a_real_file_added_in_a_listed_folder_is_a_change() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("src")).unwrap();
    let evaluator = Evaluator::new(&top);
    let row = evaluator.now(LIST, "src");
    let mut changes = Changes::new(&top).unwrap();
    settle(&top.join("src"));
    let started = SystemTime::now();
    let file = top.join("src/new.rs");
    std::fs::write(&file, "new").unwrap();
    changes.handle_event(Ok(Event::new(EventKind::Create(CreateKind::File)).add_path(file)));
    assert_eq!(evaluator.changed_since(&[row], started, None), Some("src".into()));
    assert_eq!(changes.since(started), WatchedChanges {
        written: ["src/new.rs".into()].into(),
        named: ["src/new.rs".into()].into(),
        lost: false,
        late: false,
        mark_error: None,
    });
}

#[test]
fn a_tool_cache_written_in_a_declared_outside_folder_is_a_change() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let ext = outside.path().canonicalize().unwrap();
    let file = ext.join("data.bin");
    std::fs::write(&file, "data").unwrap();
    let evaluator = Evaluator::new(&top).with_outside(&[ext.to_string_lossy().into_owned()], None);
    settle(&ext);
    settle(&file);
    let rows = evaluator.rows_from_reads(&[file].into(), &Default::default(), &Default::default(), &Default::default(), &Default::default()).rows;
    let started = SystemTime::now();
    make_folders_with_files(&ext, &["__pycache__", ".pytest_cache"]);
    assert_eq!(evaluator.changed_since(&rows, started, None), Some(ext.to_string_lossy().into_owned()));
}

#[test]
fn a_real_file_added_in_a_declared_outside_folder_is_a_change() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let ext = outside.path().canonicalize().unwrap();
    let file = ext.join("data.bin");
    std::fs::write(&file, "data").unwrap();
    let name = ext.to_string_lossy().into_owned();
    let evaluator = Evaluator::new(&top).with_outside(&[name.clone()], None);
    settle(&ext);
    settle(&file);
    let rows = evaluator.rows_from_reads(&[file].into(), &Default::default(), &Default::default(), &Default::default(), &Default::default()).rows;
    let started = SystemTime::now();
    std::fs::write(ext.join("new.bin"), "new").unwrap();
    let folder_row = rows.iter().any(|row| row.kind == OUT && row.name == name);
    let changed = evaluator.changed_since(&rows, started, None);
    assert_eq!((folder_row, changed), (true, Some(name)), "outside folder row and change");
}

#[test]
fn walking_outside_again_refreshes_the_folder_row_after_a_new_name() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let ext = outside.path().canonicalize().unwrap();
    let file = ext.join("data.bin");
    std::fs::write(&file, "data").unwrap();
    let name = ext.to_string_lossy().into_owned();
    let evaluator = Evaluator::new(&top).with_outside(&[name.clone()], None);
    let folder_hash = || {
        evaluator.rows_from_reads(&[file.clone()].into(), &Default::default(), &Default::default(), &Default::default(), &Default::default())
            .rows.into_iter().find(|row| row.kind == OUT && row.name == name).unwrap().hash
    };
    let first = folder_hash();
    std::fs::write(ext.join("new.bin"), "new").unwrap();
    let before_hook = folder_hash();
    evaluator.walk_outside_again();
    let after_hook = folder_hash();
    assert_eq!((before_hook == first, after_hook != first), (true, true));
}

#[test]
fn a_folder_event_with_no_name_change_is_not_a_change() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("src")).unwrap();
    let cases = [
        ("metadata", EventKind::Modify(ModifyKind::Metadata(MetadataKind::Any)), false),
        ("any", EventKind::Any, false),
        ("data", EventKind::Modify(ModifyKind::Data(DataChange::Any)), false),
        ("create folder", EventKind::Create(CreateKind::Folder), true),
    ];
    let mut failures = Vec::new();
    for (case, kind, reported) in cases {
        let mut changes = Changes::new(&top).unwrap();
        changes.handle_event(Ok(Event::new(kind).add_path(top.join("src"))));
        let expected = if reported { ["src".into()].into() } else { Default::default() };
        let actual = changes.since(UNIX_EPOCH);
        if actual.written != expected || actual.lost {
            failures.push((case, actual));
        }
    }
    assert!(failures.is_empty(), "folder events reported incorrectly: {failures:?}");
}

#[test]
fn names_the_walk_passes_over_leave_a_listing_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("src")).unwrap();
    let evaluator = Evaluator::new(&top);
    let first = evaluator.now(LIST, ".").hash;
    make_folders_with_files(&top, &[".venv", "target", ".pytest_cache", "__pycache__"]);
    evaluator.forget();
    let after_caches = evaluator.now(LIST, ".").hash;
    std::fs::write(top.join("README"), "new").unwrap();
    evaluator.forget();
    let after_file = evaluator.now(LIST, ".").hash;
    assert_eq!(after_caches, first, "passed-over folder names");
    assert!(first.starts_with("names:"), "listing hash prefix: {first}");
    assert_ne!(after_file, first, "real file name");
}
