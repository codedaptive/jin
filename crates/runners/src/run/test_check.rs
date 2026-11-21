//! `check`: a test-only check with every field but its kind, runner and words at its plainest.

use std::collections::BTreeMap;

use checks::{Check, Cover, Kind};

/// A check of `kind` run by `runner` with the words `run`, declared in the top-level `tensile.toml`, with no
/// tools, env, limit, results or `broken_when`.
pub(crate) fn check(kind: Kind, runner: Option<&str>, run: &[&str]) -> Check {
    Check {
        id: "example".into(),
        file: "tensile.toml".into(),
        line: 1,
        col: 1,
        run: run.iter().map(|word| (*word).into()).collect(),
        kind,
        runner: runner.map(str::to_owned),
        cover: Cover::Repository,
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
