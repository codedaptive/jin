// codechi:test zut
use super::{widest_cover, Execution, Row, LIST, WT};
use crate::execute::tests::Source;
use std::path::Path;

#[test]
fn tracked_files_and_each_ancestor_once() {
    for (files, expected) in [
        (vec![], vec![Row::new(LIST, ".", "fixed")]),
        (vec!["a.rs", "x/y/z.rs"], vec![
            Row::new(WT, "a.rs", "fixed"), Row::new(WT, "x/y/z.rs", "fixed"),
            Row::new(LIST, ".", "fixed"), Row::new(LIST, "x", "fixed"), Row::new(LIST, "x/y", "fixed"),
        ]),
    ] {
        let ctx = Execution {
            config: &Default::default(), tracked: &files.into_iter().map(String::from).collect(),
            evaluator: &Source::default(), state: Path::new("/state"), tracer: &tracer_fake::Fake::new([]),
            tools: None, events: None,
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        assert_eq!(widest_cover(&ctx), expected);
    }
}

#[test]
fn declared_outside_folder_is_covered_by_its_canonical_name() {
    use cjin_evaluator::Evaluator;
    use cjin_rows::{RowSource, OUT};

    let top = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = top.path().canonicalize().unwrap();
    let canonical = outside.path().canonicalize().unwrap();
    let declared = outside.path().join(".").to_string_lossy().into_owned();
    let name = canonical.to_string_lossy().into_owned();
    assert_ne!(declared, name);
    std::fs::write(outside.path().join("first"), "data").unwrap();
    let config = cjin_cases::JinConfig { outside: vec![declared], ..Default::default() };
    let evaluator = Evaluator::new(&top).with_outside(&config.outside);
    let ctx = Execution {
        config: &config, tracked: &Default::default(), evaluator: &evaluator,
        state: Path::new("/state"), tracer: &tracer_fake::Fake::new([]), tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let rows: Vec<_> = widest_cover(&ctx).into_iter().filter(|row| row.kind == OUT).collect();
    let names: std::collections::BTreeSet<_> = rows.iter().map(|row| row.name.clone()).collect();
    assert_eq!(names, std::collections::BTreeSet::from([
        name.clone(), canonical.join("first").to_string_lossy().into_owned(),
    ]));
    let folder_rows: Vec<_> = rows.iter().filter(|row| row.name == name).collect();
    assert_eq!(folder_rows.len(), 1);
    let row = folder_rows[0];
    assert!(row.hash.starts_with("names:"));
    let unchanged = Evaluator::new(&top).with_outside(&config.outside);
    assert_eq!(unchanged.current(row), row.hash);
    std::fs::write(outside.path().join("second"), "new").unwrap();
    let changed = Evaluator::new(&top).with_outside(&config.outside);
    assert_ne!(changed.current(row), row.hash);
}
