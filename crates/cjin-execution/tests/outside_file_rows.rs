// codechi:test zit
use cjin_execution::{widest_cover, Execution};
use std::path::Path;

#[test]
fn declared_outside_folder_covers_nested_file() {
    use cjin_evaluator::Evaluator;
    use cjin_rows::{RowSource, OUT};

    let top = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let declared = outside.path();
    std::fs::create_dir(outside.path().join("sub")).unwrap();
    std::fs::write(outside.path().join("sub/a.bin"), b"data").unwrap();
    let config = cjin_cases::JinConfig {
        outside: vec![outside.path().to_string_lossy().into_owned()], ..Default::default()
    };
    let evaluator = Evaluator::new(top.path()).with_outside(&config.outside, None);
    let ctx = Execution {
        config: &config, tracked: &Default::default(), evaluator: &evaluator,
        state: Path::new("/state"), tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let rows: Vec<_> = widest_cover(&ctx).unwrap().into_iter().filter(|row| row.kind == OUT).collect();
    let names: std::collections::BTreeSet<_> = rows.iter().map(|row| row.name.clone()).collect();
    assert_eq!(names, std::collections::BTreeSet::from([
        declared.to_string_lossy().into_owned(),
        declared.join("sub/a.bin").to_string_lossy().into_owned(),
    ]));
    assert_eq!(rows.len(), 2);
    let folder = rows.iter().find(|row| row.name == declared.to_string_lossy().into_owned()).unwrap();
    assert!(folder.hash.starts_with("names:"));
    let row = rows.iter().find(|row| row.name == declared.join("sub/a.bin").to_string_lossy()).unwrap();
    let first = Evaluator::new(top.path()).with_outside(&config.outside, None).now(OUT, &row.name).hash;
    let second = Evaluator::new(top.path()).with_outside(&config.outside, None).now(OUT, &row.name).hash;
    assert_eq!(first, second);
    assert_eq!(first, row.hash);
    std::fs::write(outside.path().join("sub/a.bin"), b"edit").unwrap();
    let changed = Evaluator::new(top.path()).with_outside(&config.outside, None);
    assert_ne!(changed.now(OUT, &row.name).hash, row.hash);
}

#[test]
fn declared_outside_file_is_covered_once_and_tracks_bytes() {
    use cjin_evaluator::Evaluator;
    use cjin_rows::{RowSource, OUT};

    let top = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("a.bin");
    std::fs::write(&file, b"before").unwrap();
    let name = plain_path::canonical(&file, |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap().to_string_lossy().into_owned();
    let config = cjin_cases::JinConfig { outside: vec![name.clone()], ..Default::default() };
    let evaluator = Evaluator::new(top.path()).with_outside(&config.outside, None);
    let ctx = Execution {
        config: &config, tracked: &Default::default(), evaluator: &evaluator,
        state: Path::new("/state"), tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let rows: Vec<_> = widest_cover(&ctx).unwrap().into_iter().filter(|row| row.kind == OUT).collect();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.name, name);
    let unchanged = Evaluator::new(top.path()).with_outside(&config.outside, None);
    assert_eq!(unchanged.now(OUT, &row.name).hash, row.hash);
    std::fs::write(&file, b"after").unwrap();
    let changed = Evaluator::new(top.path()).with_outside(&config.outside, None);
    assert_ne!(changed.now(OUT, &row.name).hash, row.hash);
}
