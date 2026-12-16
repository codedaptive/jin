//! What remains to do after `cjin new-test` creates a file (ruling 44).
use cjin_cases::JinConfig;

/// The steps left for the new test file `file`: tracking it in git, wiring it into its runner (by language and place), writing tests the
/// runner lists (or `prove` refuses the file, ruling 45), and adding its folder to a runner's roots when no runner of
/// `config` looks there.
pub(crate) fn remaining(config: &JinConfig, file: &str, top: &std::path::Path) -> Vec<String> {
    let (folder, name) = file.rsplit_once('/').unwrap_or(("", file));
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let ext = name.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()).unwrap_or_default();
    let parts: Vec<&str> = folder.split('/').filter(|p| !p.is_empty()).collect();
    let mut steps = vec![format!(
        "Track it: git add {file}. Ting indexes, and a runner's traced listing reads, only files git knows; an untracked \
         file is not found as a test, and a listing that reads it is refused."
    )];
    match ext.as_str() {
        "rs" => match parts.iter().rposition(|p| *p == "tests") {
            Some(at) if at + 1 == parts.len() => steps.push(format!(
                "Write #[test] functions in it. Cargo builds {file} as a test target of its own; nothing else is needed."
            )),
            Some(at) if name == "main.rs" && at + 2 == parts.len() => steps.push(format!(
                "Write #[test] functions in it. Cargo builds {folder}/ as one test target, from this main.rs."
            )),
            Some(_) => steps.push(format!(
                "Wire it into its test target: add `mod {stem};` to the main.rs (or mod.rs) of {folder}/ (Jin never \
                 changes an existing file). Then write #[test] functions in it."
            )),
            None => steps.push(format!(
                "Wire it into its crate: add `#[cfg(test)] mod {stem};` to the module that holds {folder}/ (Jin never \
                 changes an existing file); `use super::*;` in it reaches the module's private items. Then write \
                 #[test] functions in it."
            )),
        },
        "py" | "pyi" => {
            if !(stem.starts_with("test_") || stem.ends_with("_test")) {
                steps.push(format!(
                    "Rename it to test_{stem}.py or {stem}_test.py: pytest collects only files named so (unless its \
                     python_files setting says otherwise)."
                ));
            }
            steps.push("Write functions named test_* in it; pytest collects them.".to_string());
        }
        "swift" => steps.extend(swift_steps(config, file, folder, stem, top)),
        _ => steps.push("Write the tests in the form its runner collects.".to_string()),
    }
    let watched = config.runners.iter().any(|runner| runner.roots.iter().any(|root| {
        let root = root.path.trim_end_matches('/');
        root.is_empty() || file.strip_prefix(root).is_some_and(|rest| rest.starts_with('/'))
    }));
    if !watched {
        let roots: Vec<String> = config.runners.iter().map(|r| format!("{} ({})", r.name, r.kind)).collect();
        let runners = if roots.is_empty() { "jin.toml has none".to_string() } else { roots.join(", ") };
        steps.push(format!(
            "No runner of jin.toml looks in {folder}/: add the folder that holds it to a [[runner]] table's roots \
             (runners: {runners}), or no test in it is listed."
        ));
    }
    steps.push("Run it until it fails for the right reason, then make it pass. A declared file in which the runner \
        lists no test is refused by prove."
        .to_string());
    steps
}

/// The Swift steps for `file` (in `folder`, named `stem`): SwiftPM builds a test file only as a source of a test target
/// (inside its folder, not excluded, among the sources it lists when it lists them), as the manifest of the package at
/// the swift runner's root that holds the file declares it (`swift package dump-package`, ruling 82); and Jin asks
/// Ting where each listed test is declared (rulings 58 and 81), so each test function is declared once. SwiftPM reads
/// the manifest with a scratch folder of its own, outside the checkout and Jin's state, removed before this returns:
/// a preview (`--print`) writes nothing.
fn swift_steps(config: &JinConfig, file: &str, folder: &str, stem: &str, top: &std::path::Path) -> Vec<String> {
    let runner = config.runners.iter().filter(|r| r.kind == "swift")
        .filter(|r| r.roots.iter().any(|root| cjin_cases::path_within(&root.path, file))).max_by_key(|r| r.roots.len());
    let found = runner.and_then(|r| cjin_runner_swift::package_root(r, file)).filter(|root| top.join(root).join("Package.swift").is_file());
    let mut steps = Vec::new();
    match (runner, found) {
        (Some(runner), Some(root)) => {
            let scratch = std::env::temp_dir().join(format!("cjin-new-test-{}", std::process::id()));
            let read = cjin_runner_swift::places(top, &root, runner.program.as_deref(), &scratch);
            let _ = std::fs::remove_dir_all(&scratch);
            match read {
                Ok(places) => {
                    let tests: Vec<&cjin_runner_swift::Place> = places.iter().filter(|p| p.test).collect();
                    let shown = if root.is_empty() { "." } else { root.as_str() };
                    let near = tests.iter().filter(|p| cjin_cases::path_within(&p.folder, file)).max_by_key(|p| p.folder.len());
                    match (tests.iter().filter(|p| p.holds(file)).max_by_key(|p| p.folder.len()), near) {
                        (Some(place), _) => steps.push(format!(
                            "SwiftPM builds it as part of test target {} ({}), as {shown}/Package.swift declares it.", place.name, place.folder
                        )),
                        (None, Some(place)) => steps.push(format!(
                            "Move it: {}/ is test target {}'s folder, but {shown}/Package.swift {} so SwiftPM never builds it there. \
                             Put it where that target takes its sources from.", place.folder, place.name,
                            if place.exclude.iter().any(|e| cjin_cases::path_within(e, file)) { "excludes it," } else { "lists that target's sources, and not this file," }
                        )),
                        (None, None) if tests.is_empty() => steps.push(format!(
                            "{shown}/Package.swift declares no test target: add a .testTarget(name: ..., dependencies: [...]) whose \
                             folder holds {file} (Jin never changes an existing file)."
                        )),
                        (None, None) => steps.push(format!(
                            "Move it into a test target's folder: SwiftPM builds a test file only there, and {folder}/ is none \
                             (test targets of {shown}/Package.swift: {}).",
                            tests.iter().map(|p| format!("{} in {}/", p.name, p.folder)).collect::<Vec<_>>().join(", ")
                        )),
                    }
                }
                Err(why) => steps.push(format!(
                    "Put it in a test target's folder; Jin could not read {}/Package.swift to say which ({why}).",
                    if root.is_empty() { "." } else { &root }
                )),
            }
        }
        (Some(_), None) => steps.push(format!(
            "No Package.swift lies at or above {folder}/: put it in a test target's folder of a Swift package."
        )),
        (None, _) => steps.push(format!(
            "Keep it in a test target's folder of a Swift package ({folder}/ now), and add that package's folder to a \
             [[runner]] of kind swift."
        )),
    }
    steps.push(format!(
        "Write the tests below the declaration line: `import XCTest` and a class {stem}: XCTestCase with test methods, or \
         `import Testing` and @Test functions. Jin asks Ting where each test SwiftPM lists is declared: declare each test \
         method or free @Test function once, and keep the index current (ccting sync). A test Ting cannot place in one \
         file of its target is a test of that target as a whole, run whenever any file the target is built from changes \
         (ruling 81)."
    ));
    steps
}
