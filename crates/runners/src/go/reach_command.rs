use super::is_go_launcher::is_go_launcher;
use crate::run::tool_at;
use std::path::Path;

/// go's flags that take no value word: a word after one of these is not its value.
const BOOLEAN_FLAGS: &[&str] = &[
    "-v",
    "-short",
    "-race",
    "-cover",
    "-json",
    "-failfast",
    "-benchmem",
    "-x",
    "-n",
    "-a",
    "-msan",
    "-asan",
    "-trimpath",
    "-work",
    "-linkshared",
    "-modcacherw",
];

/// The check's `run` words narrowed to the test files `files` names (s13 `--reach`): the packages holding them,
/// `./<dir>` for each file's folder (`.` for a file in the check's folder), distinct, first seen first, go right after
/// the first `test` word after the go word, and `run`'s own package words are removed. A package word is a word after
/// `test` and before `-args` that does not start with `-` and is not a flag's value; a value is the word after a
/// `-flag` that has no `=` and is not one of `BOOLEAN_FLAGS`. Words after `-args` go to the test binary and stay as
/// they are.
/// A package runs every test file in its folder, so the run holds more than the set's tests, never fewer.
/// None, and the check runs whole, when `files` is empty, a file does not end `_test.go`, `run` does not start go
/// (`tool_at`, `is_go_launcher`, as `named_command` reads it) or no word after the go word is exactly `test`.
/// `_folder` and `_at_top` are not used by this runner.
pub(crate) fn reach_command(run: &[String], files: &[String], _folder: &Path, _at_top: bool) -> Option<Vec<String>> {
    let packages = packages(files)?;
    let go_at = tool_at(run, "go", is_go_launcher)?;
    let test_at = run.iter().skip(go_at + 1).position(|word| word == "test")? + go_at + 1;
    let args_at = run.iter().skip(test_at).position(|word| word == "-args").map_or(run.len(), |at| at + test_at);
    let mut words = run[..=test_at].to_vec();
    words.extend(packages);
    let mut is_value = false;
    for word in &run[test_at + 1..args_at] {
        if is_value || word.starts_with('-') {
            words.push(word.clone());
        }
        is_value = !is_value && word.starts_with('-') && !word.contains('=') && !BOOLEAN_FLAGS.contains(&word.as_str());
    }
    words.extend_from_slice(&run[args_at..]);
    Some(words)
}

/// The packages holding `files`, distinct, first seen first; None when `files` is empty or a file is not a test file.
fn packages(files: &[String]) -> Option<Vec<String>> {
    if files.is_empty() {
        return None;
    }
    let mut packages: Vec<String> = Vec::new();
    for file in files {
        if !file.ends_with("_test.go") {
            return None;
        }
        let package = file.rsplit_once('/').map_or_else(|| ".".to_string(), |(folder, _)| format!("./{folder}"));
        if !packages.contains(&package) {
            packages.push(package);
        }
    }
    Some(packages)
}
