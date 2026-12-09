//! `reach_unplaced`: the files a check's runner reads by name, which Tessera cannot place (spec s13 `--reach`).

use checks::Check;

use crate::run::reader_for;

/// Globs of the files the check's runner's tool reads by name, with no import naming them: Tessera cannot place a
/// change to one, so a change matching one sends the reach run whole. The pinning files are not repeated here
/// (`pinning_files_for` gives those). A glob with no `/` matches a file name at any depth (`conftest.py`), one with
/// `/` that folder path at any depth (`.cargo/config.toml`, `testdata/**`); `*` stays within a segment, `**` crosses
/// them. Empty when the check has no runner (a measure, drive or model, an unregistered runner), is a `command`
/// check, or its runner has no such files (swift, junit).
pub fn reach_unplaced(check: &Check) -> Vec<String> {
    reader_for(check)
        .ok()
        .and_then(|reader| reader.runner())
        .map_or_else(Vec::new, |runner| runner.reach_unplaced.iter().map(|glob| (*glob).to_owned()).collect())
}
