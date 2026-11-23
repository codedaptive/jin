//! `versions_for`: a check's tool versions, asked in a given command's folder and environment.
//!
//! It starts programs, so it has no unit tests; which tools it asks for and how it reads them are `versions_from`'s,
//! and which program and arguments ask each one are the runner's `version_probe`'s, both tested there.
//! tests/run_check proves it.

use std::collections::BTreeMap;

use checks::Check;

use super::reader_for::reader_for;
use super::version_output::version_output;
use super::versions_from::versions_from;

/// Tool name to version for `check`'s run (spec s7), each tool asked from `base`'s folder and with `base`'s
/// environment, by the check's runner's `version_probe` or, with none, as `<tool> --version`. A runner's tool that
/// cannot be run or read is left out; a declared one is recorded as `(unreadable)`.
pub(crate) fn versions_for(check: &Check, base: &procio::Cmd) -> BTreeMap<String, String> {
    let probe = reader_for(check).ok().and_then(|reader| reader.runner()?.version_probe);
    versions_from(check, &|tool| {
        let (program, args) = match probe {
            Some(probe) => probe(tool, base, &|name| std::env::var_os(name)),
            None => (tool.into(), vec!["--version".into()]),
        };
        version_output(base, &program, &args)
    })
}
