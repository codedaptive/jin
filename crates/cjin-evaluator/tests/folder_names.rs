// codechi:test zit
use cjin_evaluator::{watch::Changes, Evaluator};
use cjin_rows::{Row, RowSource, LIST, OUT, STAT, WT};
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
        ("src stat", Row::new(STAT, "src", "d")),
        ("src worktree", Row::new(WT, "src", "d")),
    ];
    settle(&top.join("src"));
    let started = SystemTime::now();
    make_folders_with_files(&top, &[".pytest_cache", "__pycache__", "src/__pycache__", "src/.pytest_cache"]);
    let failures: Vec<_> = rows.into_iter().filter_map(|(case, row)| {
        evaluator.changed_since(&[row], started).map(|actual| (case, actual))
    }).collect();
    assert!(failures.is_empty(), "folder rows reported changed: {failures:?}");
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
    assert_eq!(evaluator.changed_since(&[row], started), Some("src".into()));
    assert_eq!(changes.since(started), (["src/new.rs".into()].into(), false));
}

#[test]
fn a_tool_cache_written_in_a_declared_outside_folder_keeps_the_run() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let ext = outside.path().canonicalize().unwrap();
    let file = ext.join("data.bin");
    std::fs::write(&file, "data").unwrap();
    let evaluator = Evaluator::new(&top).with_outside(&[ext.to_string_lossy().into_owned()]);
    settle(&ext);
    settle(&file);
    let started = SystemTime::now();
    make_folders_with_files(&ext, &["__pycache__", ".pytest_cache"]);
    let rows = evaluator.rows_from_reads(&[file].into(), &Default::default(), &Default::default(), &Default::default()).rows;
    assert_eq!(evaluator.changed_since(&rows, started), None);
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
    let evaluator = Evaluator::new(&top).with_outside(&[name.clone()]);
    settle(&ext);
    settle(&file);
    let started = SystemTime::now();
    std::fs::write(ext.join("new.bin"), "new").unwrap();
    let rows = evaluator.rows_from_reads(&[file].into(), &Default::default(), &Default::default(), &Default::default()).rows;
    let folder_row = rows.iter().any(|row| row.kind == OUT && row.name == name);
    let changed = evaluator.changed_since(&rows, started);
    assert_eq!((folder_row, changed), (true, Some(name)), "outside folder row and change");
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
        if actual != (expected, false) {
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
