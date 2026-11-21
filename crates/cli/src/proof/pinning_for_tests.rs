use std::collections::BTreeMap;

use checks::{Check, Cover, Kind};

use super::pinning_for;

fn check(runner: Option<&str>) -> Check {
    Check {
        id: "unit".into(),
        file: "tensile.toml".into(),
        line: 1,
        col: 1,
        run: vec!["make".into(), "test".into()],
        kind: Kind::Test,
        runner: runner.map(str::to_string),
        cover: Cover::Repository,
        starts: None,
        also: Vec::new(),
        outside: Vec::new(),
        ignore: Vec::new(),
        env: BTreeMap::new(),
        tools: Vec::new(),
        level: None,
        limit_secs: None,
        results: None,
        broken_when: Vec::new(),
        platforms: Vec::new(),
        fresh: None,
        parallel: false,
        signed: false,
    }
}

#[test]
fn pinning_for_names_the_cargo_runners_files_only() {
    let rows: [(Option<&str>, &[&str]); 3] = [
        (Some("cargo"), &["Cargo.lock", "rust-toolchain.toml", "rust-toolchain"]),
        (Some("pytest"), &[]),
        (None, &[]),
    ];
    for (runner, want) in rows {
        assert_eq!(pinning_for(&check(runner)), want.to_vec(), "runner {runner:?}");
    }
}
