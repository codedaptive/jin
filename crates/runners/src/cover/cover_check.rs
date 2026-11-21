//! `cover_check`: a test-only check with only its cover and runner set.

use std::collections::BTreeMap;

use checks::{Check, Cover, Kind};

/// A test check covering `cover`, run by `runner`, with no `also`, `starts`, `ignore` or results file.
pub(crate) fn cover_check(cover: Cover, runner: Option<&str>) -> Check {
    Check {
        id: "example".into(),
        file: "tensile.toml".into(),
        line: 1,
        col: 1,
        run: vec!["true".into()],
        kind: Kind::Test,
        runner: runner.map(str::to_owned),
        cover,
        starts: None,
        also: vec![],
        outside: vec![],
        ignore: vec![],
        env: BTreeMap::new(),
        tools: vec![],
        level: None,
        limit_secs: None,
        results: None,
        broken_when: vec![],
        platforms: vec![],
        fresh: None,
        parallel: false,
        signed: false,
    }
}
