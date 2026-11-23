use super::failed_command::LAUNCHERS;
use crate::run::tool_at;

/// cargo's flags that pick which targets a run builds and tests, each also written `<flag>=<value>`.
const TARGET_FLAGS: &[&str] = &[
    "--lib",
    "--bins",
    "--bin",
    "--tests",
    "--test",
    "--examples",
    "--example",
    "--benches",
    "--bench",
    "--all-targets",
    "--doc",
];

/// cargo's flags that pick packages beyond the one in the check's folder, or a manifest other than its Cargo.toml (the
/// one the caller read), each also written `<flag>=<value>`.
const OTHER_PACKAGE_FLAGS: &[&str] = &["--workspace", "--all", "--exclude", "--manifest-path"];

/// The check's `run` words narrowed to the test files `files` names (s13 `--reach`), inserted just before `run`'s first
/// `--` (at the end when it has none): `--lib` when the package has a library (`lib`), then `--bins --examples`, then
/// `--test <t>` for each distinct integration-test target a file names, first seen first. A reach run may run more
/// than a change needs, never less than the check's whole run would for it (S-122), so it keeps every target a plain
/// `cargo test` builds or tests except the integration tests no file names: Tessera cannot place unit tests (inline
/// `#[cfg(test)]` modules, sibling `*_tests.rs` files), so the unit tests of the library and of every binary
/// (`src/main.rs`, `src/bin/`) all run, and the examples are built as a whole run builds them. `--lib` comes only with
/// `lib` because cargo refuses `--lib` in a package with no library. Doc tests are the one part a target-flag run
/// leaves out, so the caller gives None, not this, for a package that has any. For the same reasons a file under
/// `src/` adds nothing, and an empty set gives the always-run flags alone.
/// A file is read from its first `src` or `tests` segment: by default cargo finds an integration-test target at
/// `tests/<t>.rs` or `tests/<t>/main.rs`, so those two forms are target `<t>`. A `[[test]]` entry in Cargo.toml can
/// name another path: a path of the form `tests/<t>.rs` or `tests/<t>/main.rs` is still read as target `<t>`, and
/// `--test <t>` fails the run loudly where cargo names that target otherwise (a `[[test]]` that renames it, or
/// `autotests = false`); a `[[test]]` path of any other form gives None.
/// None, and the check runs whole, when: a file is any other file under `tests/` (`tests/<t>/<m>.rs`, deeper), since
/// from the path a module file of target `<t>` and a helper folder such as `tests/common/` look alike, and
/// `--test common` is not a target; a file is not `.rs` or has no `src` or `tests` segment; `run` does not start cargo
/// (`tool_at`, as `failed_command` reads it); `run`, before its first `--`, already picks targets (one of
/// `TARGET_FLAGS`, alone or with `=`), which added flags would widen; `run`, before its first `--`, picks packages
/// outside the check's folder (`--workspace`, `--all`, `--exclude`) or another manifest (`--manifest-path`), alone or
/// with `=`, whose package the caller did not read and whose files it has left out of the set, so narrowing could run
/// less than it should; `run`, before its first `--`, names a package (`-p <name>`, `-p<name>`, `--package <name>`,
/// `--package=<name>`, or a `-p` with no name after it) other than `own_package`, or names one when `own_package` is
/// None. `own_package` is the check folder's own `[package] name`, given by the caller only when that folder is the
/// repository top: a package `-p` names otherwise can be a member or path dependency whose manifest and source the
/// caller did not read, or, from a subfolder, lie outside the folder, whose files the caller has left out of the set,
/// and a narrowed run would then claim proof it did not run. A `-p` that names the root's own package stays and the
/// run narrows.
pub(crate) fn reach_words(
    run: &[String],
    files: &[String],
    own_package: Option<&str>,
    lib: bool,
) -> Option<Vec<String>> {
    tool_at(run, "cargo", |name| LAUNCHERS.contains(&name))?;
    let separator = run.iter().position(|word| word == "--").unwrap_or(run.len());
    let widens = |word: &String| is_flag(word, TARGET_FLAGS) || is_flag(word, OTHER_PACKAGE_FLAGS);
    if run[..separator].iter().any(widens)
        || named_packages(&run[..separator])?.into_iter().any(|name| Some(name) != own_package)
    {
        return None;
    }
    let mut targets: Vec<&str> = Vec::new();
    for file in files {
        if let Some(target) = reached_target(file)? {
            if !targets.contains(&target) {
                targets.push(target);
            }
        }
    }
    let mut words = run[..separator].to_vec();
    if lib {
        words.push("--lib".to_string());
    }
    words.extend(["--bins".to_string(), "--examples".to_string()]);
    for target in targets {
        words.extend(["--test".to_string(), target.to_string()]);
    }
    words.extend_from_slice(&run[separator..]);
    Some(words)
}

/// Whether `word` is one of `flags`, alone or followed by `=`.
fn is_flag(word: &str, flags: &[&str]) -> bool {
    flags
        .iter()
        .any(|flag| word.strip_prefix(flag).is_some_and(|rest| rest.is_empty() || rest.starts_with('=')))
}

/// The packages `words` name, in order: the word after `-p` or `--package`, or the value joined to it (`-p<name>`,
/// `--package=<name>`, taken as written, so `-p=root` names `=root`). None when a `-p` or `--package` ends the words
/// with no name after it.
fn named_packages(words: &[String]) -> Option<Vec<&str>> {
    let mut names = Vec::new();
    let mut words = words.iter().map(String::as_str);
    while let Some(word) = words.next() {
        let name = if word == "-p" || word == "--package" {
            words.next()?
        } else if let Some(name) = word.strip_prefix("--package=").or_else(|| word.strip_prefix("-p")) {
            name
        } else {
            continue;
        };
        names.push(name);
    }
    Some(names)
}

/// The test target a file is in: `Some(Some(t))` for a file of target `t`, `Some(None)` for a file under `src/` (the
/// library or a binary), None for a file no narrowed run holds by name.
fn reached_target(file: &str) -> Option<Option<&str>> {
    let segments: Vec<&str> = file.strip_suffix(".rs")?.split('/').collect();
    let at = segments.iter().position(|segment| *segment == "src" || *segment == "tests")?;
    match (segments[at], &segments[at + 1..]) {
        ("tests", [target] | [target, "main"]) => Some(Some(*target)),
        ("src", [_, ..]) => Some(None),
        _ => None,
    }
}
