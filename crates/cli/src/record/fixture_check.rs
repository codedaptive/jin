//! Test fixture for the record module: a check with every optional field empty.
use std::collections::BTreeMap;

use checks::{Check, Cover, Kind};

/// A `make test` command check at line 1, column 1 of the top `tensile.toml`, covering the whole repository, every
/// other field empty, absent or false.
pub(super) fn check() -> Check {
    Check {
        id: "unit".into(),
        file: "tensile.toml".into(),
        line: 1,
        col: 1,
        run: vec!["make".into(), "test".into()],
        kind: Kind::Command,
        runner: None,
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
