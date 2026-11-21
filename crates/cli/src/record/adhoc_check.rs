//! adhoc_check: the check `tn run -- <command>` runs when there is no check file (spec s4).
use std::collections::BTreeMap;

use checks::{runner_from_run, Check, Cover, Kind};

/// The check for `tn run -- <words>`: its id is the command's own words joined by spaces, it is declared at line 1,
/// column 1 of a `tensile.toml` at the top (so it runs from the top) and covers the whole repository. Its runner is
/// the one `checks::runner_from_run` works out from the words; with one it is a `test` check, without one a
/// `command` check, whose exit status is the verdict. Every other field is empty, absent or false.
pub fn adhoc_check(words: &[String]) -> Check {
    let runner = runner_from_run(words).map(str::to_string);
    Check {
        id: words.join(" "),
        file: "tensile.toml".to_string(),
        line: 1,
        col: 1,
        run: words.to_vec(),
        kind: if runner.is_some() { Kind::Test } else { Kind::Command },
        runner,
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
