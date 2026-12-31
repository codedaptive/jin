use super::unit_writes;
use cjin_tracer::{Process, Traced};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn process(parent: u32, writes: &[PathBuf]) -> Process {
    Process { parent, image: PathBuf::new(), paths: BTreeMap::new(), writes: writes.iter().cloned().collect(), unresolved: Default::default(), removed: Default::default(), renamed: Default::default(), unresolved_removed: Default::default(), unresolved_rename_from: Default::default(), unresolved_rename_to: Default::default() }
}

#[test]
fn unit_writes_names_what_each_units_processes_wrote_under_top() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let at = |name: &str| top.join(name);
    let owners = BTreeMap::from([(10, 0), (30, 1)]);
    let rows: Vec<(&str, Vec<(u32, Process)>, [&[&str]; 2])> = vec![
        ("owned process", vec![(10, process(1, &[at("target/a.rlib")]))], [&["target/a.rlib"], &[]]),
        ("unresolved parent", vec![(10, process(1, &[at("blocked\0parent/output")]))], [&["blocked\0parent/output"], &[]]),
        ("child of an owned process", vec![(10, process(1, &[])), (11, process(10, &[at("target/a.o")]))],
            [&["target/a.o"], &[]]),
        ("unowned process", vec![(20, process(21, &[at("x")])), (21, process(20, &[at("y")]))], [&[], &[]]),
        ("a path outside top", vec![(10, process(1, &[PathBuf::from("/outside/top/file"), at("in")]))], [&["in"], &[]]),
        ("duplicates from two processes of one unit",
            vec![(10, process(1, &[at("t/a.d"), at("t/b")])), (11, process(10, &[at("t/a.d"), at("t/0")]))],
            [&["t/0", "t/a.d", "t/b"], &[]]),
        ("two units kept apart", vec![(10, process(1, &[at("a")])), (30, process(1, &[at("b")]))], [&["a"], &["b"]]),
    ];
    let mut failed = Vec::new();
    for (name, processes, expected) in rows {
        let trace = Traced { processes: processes.into_iter().collect(), ..Default::default() };
        let got = unit_writes(&owners, &trace, 2, top).unwrap();
        let expected: Vec<Vec<String>> = expected.iter().map(|files| files.iter().map(|f| f.to_string()).collect()).collect();
        if got != expected {
            failed.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
