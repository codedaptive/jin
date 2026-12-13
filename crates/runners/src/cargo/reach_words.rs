use super::cargo_name_words::cargo_name_words;
use super::failed_command::LAUNCHERS;
use super::is_flag::is_flag;
use super::libtest_words::libtest_words;
use super::reach_package::ReachPackage;
use super::reached::Reached;
use super::reached_file::reached_file;
use crate::run::tool_at;
use crate::runner::{CANNOT_NAME, NO_TEST_NAMED};
use std::collections::HashSet;

pub(super) const TARGET_FLAGS: &[&str] = &[
    "--lib", "--bins", "--bin", "--tests", "--test", "--examples", "--example", "--benches", "--bench", "--all-targets",
    "--doc",
];
const NO_TARGET: &str = "a named test file is in no target: ";
const OTHER_PACKAGE_FLAGS: &[&str] = &["--workspace", "--all", "--exclude"];

pub(crate) fn reach_words(run: &[String], files: &[String], package: &ReachPackage) -> Result<Vec<String>, String> {
    let cargo_at = tool_at(run, "cargo", |name| LAUNCHERS.contains(&name)).ok_or(CANNOT_NAME)?;
    let separator = run.iter().position(|word| word == "--").unwrap_or(run.len());
    let (before, tail) = run.split_at(separator);
    if other_package(before, package) {
        return Err(CANNOT_NAME.to_string());
    }
    let picks = target_picks(before).ok_or(CANNOT_NAME)?;
    let kept = kept_files(files, package, &picks)?;
    let mut words = before.to_vec();
    if picks.is_empty() {
        add_targets(&mut words, &kept, package.lib);
    }
    let after = tail.get(1..).unwrap_or_default();
    let (Some(indices), Some((options, mut names)), Some(mut filters)) = (
        cargo_name_words(before, cargo_at),
        libtest_words(after),
        module_filters(&kept, package),
    ) else {
        words.extend_from_slice(tail);
        return Ok(words);
    };
    for index in indices.into_iter().rev() {
        names.push(words.remove(index));
    }
    if !names.is_empty() {
        filters.retain(|filter| names.iter().any(|name| filter.contains(name)));
    }
    if filters.is_empty() {
        return Err(NO_TEST_NAMED.to_string());
    }
    words.push("--".to_string());
    words.extend(options);
    words.extend(filters);
    Ok(words)
}

fn target_picks(words: &[String]) -> Option<Vec<(&str, &str)>> {
    let mut picks = Vec::new();
    let mut remaining = words.iter().map(String::as_str);
    while let Some(word) = remaining.next() {
        let (flag, value) = word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)));
        match flag {
            "--doc" | "--example" | "--examples" | "--bench" | "--benches" => return None,
            "--bin" | "--test" => picks.push((flag, value.or_else(|| remaining.next())?)),
            _ if TARGET_FLAGS.contains(&flag) => picks.push((flag, "")),
            _ => {}
        }
    }
    Some(picks)
}

fn kept_files<'a>(files: &'a [String], package: &ReachPackage, picks: &[(&str, &str)]) -> Result<Vec<Reached<'a>>, String> {
    let mut kept = Vec::new();
    for file in files {
        let reached = reached_file(file, package.has_main).ok_or_else(|| format!("{NO_TARGET}{file}"))?;
        if picks.is_empty() || picks.iter().any(|pick| selects(*pick, &reached)) {
            kept.push(reached);
        }
    }
    (!kept.is_empty()).then_some(kept).ok_or_else(|| NO_TEST_NAMED.to_string())
}

fn selects((flag, value): (&str, &str), file: &Reached) -> bool {
    match flag {
        "--tests" | "--all-targets" => true,
        "--lib" => matches!(file, Reached::Src { bin: false, .. }),
        "--bin" | "--bins" => matches!(file, Reached::Src { bin: true, .. }),
        _ => matches!(file, Reached::Test { target, .. } if *target == value),
    }
}

fn add_targets(words: &mut Vec<String>, kept: &[Reached], lib: bool) {
    if lib {
        words.push("--lib".to_string());
    }
    words.extend(["--bins".to_string(), "--examples".to_string()]);
    let mut seen = HashSet::new();
    for file in kept {
        if let Reached::Test { target, .. } = file {
            if seen.insert(target) {
                words.extend(["--test".to_string(), target.to_string()]);
            }
        }
    }
}

fn module_filters(kept: &[Reached], package: &ReachPackage) -> Option<Vec<String>> {
    let mut roots = HashSet::from(["src"]);
    let mut filters = Vec::new();
    for file in kept {
        let (root, filter) = match file {
            Reached::Src { root, filter, .. } | Reached::Test { root, filter, .. } => (root, filter.as_ref()?),
        };
        roots.insert(*root);
        if !filters.contains(filter) {
            filters.push(filter.clone());
        }
    }
    if roots.into_iter().any(package.moved) {
        return None;
    }
    Some(filters)
}

fn other_package(before: &[String], package: &ReachPackage) -> bool {
    before.iter().enumerate().any(|(index, word)| {
        let next = || before.get(index + 1).map(String::as_str);
        let own = |name| Some(name) == package.own_package;
        match word.as_str() {
            "--manifest-path" => !next().is_some_and(package.own_manifest),
            "-p" | "--package" => !next().is_some_and(own),
            _ if is_flag(word, OTHER_PACKAGE_FLAGS) => true,
            _ => {
                if let Some(path) = word.strip_prefix("--manifest-path=") {
                    return !(package.own_manifest)(path);
                }
                word.strip_prefix("--package=").or_else(|| word.strip_prefix("-p")).is_some_and(|name| !own(name))
            }
        }
    })
}
