//! A check built from the five fields every check has; `idle_secs` takes its default, `line` and `col` are 1, the
//! others start empty, false or None.

use std::collections::BTreeMap;

use crate::default_idle_secs::DEFAULT_IDLE_SECS;
use crate::{Check, Cover, Kind};

impl Check {
    /// A check built in code rather than read from a file, for tests and other crates. It keeps `id`, `file`, `run`,
    /// `kind` and `cover` as given; `line` and `col` are 1, the file's start; `idle_secs` is `DEFAULT_IDLE_SECS`, as
    /// for a file that does not say. Every other field is empty, false or `None`: the lists and `env` are empty, the
    /// options are `None`, and `flaky_ok` and `parallel` are false. Nothing is worked out from the given fields, unlike
    /// a check read from a file: `runner` and `starts` stay `None` whatever `run` says, and `fresh` stays `None` for a
    /// measure.
    pub fn new(id: String, file: String, run: Vec<String>, kind: Kind, cover: Cover) -> Check {
        Check {
            id,
            file,
            line: 1,
            col: 1,
            run,
            kind,
            runner: None,
            cover,
            starts: None,
            also: Vec::new(),
            outside: Vec::new(),
            ignore: Vec::new(),
            env: BTreeMap::new(),
            caller_env: Vec::new(),
            tools: Vec::new(),
            level: None,
            limit_secs: None,
            idle_secs: DEFAULT_IDLE_SECS,
            results: None,
            broken_when: Vec::new(),
            platforms: Vec::new(),
            fresh: None,
            flaky_ok: false,
            parallel: false,
        }
    }
}

#[cfg(test)]
#[path = "check_new_tests.rs"]
mod check_new_tests;
