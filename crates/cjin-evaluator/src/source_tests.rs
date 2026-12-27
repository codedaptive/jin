// codechi:test zut
use crate::Evaluator;
use cjin_rows::{Row, RowSource, ABSENT, OUT, UNREADABLE, WT};
use std::collections::BTreeSet;
use std::os::unix::net::UnixListener;

#[test]
fn rows_from_reads_records_declared_outside_sockets_and_files() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let top = root.join("top");
    std::fs::create_dir(&top).unwrap();
    let socket = root.join("socket");
    let _listener = UnixListener::bind(&socket).unwrap();
    let file = root.join("file");
    std::fs::write(&file, "x").unwrap();
    let missing = root.join("missing");
    let eval = Evaluator::new(&top).with_outside(&[
        socket.to_str().unwrap().into(), file.to_str().unwrap().into(), missing.to_str().unwrap().into(),
    ]);

    for (path, unreadable) in [(socket, true), (file, false), (missing, false)] {
        let name = path.to_str().unwrap();
        let rows = eval.rows_from_reads(&[path.clone()].into(), &Default::default(), &Default::default(), &Default::default()).rows;
        assert_eq!(rows.len(), 1, "{name}");
        assert_eq!(rows[0].kind, OUT, "{name}");
        assert_eq!(rows[0].name, name);
        assert_eq!(rows[0].hash.starts_with(UNREADABLE), unreadable, "{name}");
    }
}

#[test]
fn current_keeps_only_tracked_lock_hashes() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("Cargo.lock"), "now").unwrap();
    std::fs::write(tmp.path().join("Package.resolved"), "now").unwrap();
    let tracked = BTreeSet::from(["Cargo.lock".to_string()]);
    let eval = Evaluator::with_visible(tmp.path(), cjin_tree::CommitTree::from_paths(tracked.iter()), &tracked);
    let cases = [
        (Row::new(WT, "Cargo.lock", "an older pin"), "an older pin", true),
        (Row::new(WT, "sample/Package.resolved", "pin"), ABSENT, true),
        (Row::new(WT, "Package.resolved", "an older pin"), "an older pin", false),
    ];
    let failures: Vec<_> = cases.into_iter().filter_map(|(row, expected, equal)| {
        let actual = eval.current(&row);
        ((actual == expected) != equal).then_some((row.name, expected, equal, actual))
    }).collect();
    assert!(failures.is_empty(), "current mismatches (name, expected, equal, actual): {failures:?}");
}
