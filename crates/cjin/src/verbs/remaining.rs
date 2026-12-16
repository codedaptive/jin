//! What remains to do after `cjin new-test` creates a file (ruling 44).
use cjin_cases::JinConfig;

/// The steps left for the new test file `file`: tracking it in git, wiring it into its runner (by language and place), writing tests the
/// runner lists (or `prove` refuses the file, ruling 45), and adding its folder to a runner's roots when no runner of
/// `config` looks there.
pub(crate) fn remaining(config: &JinConfig, file: &str) -> Vec<String> {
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
        "swift" => steps.extend(swift_steps(config, file, folder, stem)),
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

/// The Swift steps for `file` (in `folder`, named `stem`): SwiftPM builds a test file only inside a test target's folder
/// (`Tests/<Target>/` of a package a swift runner looks at, unless `Package.swift` gives the target another path), and
/// Jin finds a listed test's file by the type or function that declares it, so one file declares each.
fn swift_steps(config: &JinConfig, file: &str, folder: &str, stem: &str) -> Vec<String> {
    let package = config.runners.iter().filter(|r| r.kind == "swift").flat_map(|r| r.roots.iter().map(|root| root.path.clone()))
        .filter(|root| cjin_cases::path_within(root, file)).max_by_key(String::len);
    let mut steps = Vec::new();
    let inside = package.as_deref().map(|root| file.strip_prefix(root).unwrap_or(file).trim_start_matches('/'));
    let target = inside.and_then(|rest| rest.strip_prefix("Tests/")).and_then(|rest| rest.split_once('/')).map(|(target, _)| target);
    match (&package, target) {
        (Some(root), Some(target)) => steps.push(format!(
            "SwiftPM builds it as part of test target {target} ({}): if Package.swift declares no .testTarget(name: \"{target}\", \
             dependencies: [...]), add one naming the targets it tests (Jin never changes an existing file).",
            cjin_cases::path_join(root, &format!("Tests/{target}"))
        )),
        (Some(root), None) => steps.push(format!(
            "Move it into a test target's folder: SwiftPM builds a test file only there ({}/Tests/<Target>/, or the path \
             Package.swift gives a .testTarget); {folder}/ is none.", if root.is_empty() { "." } else { root }
        )),
        (None, _) => steps.push(format!(
            "Keep it in a test target's folder of a Swift package (Tests/<Target>/; {folder}/ now), and add that package's \
             folder to a [[runner]] of kind swift."
        )),
    }
    steps.push(format!(
        "Write the tests: `import XCTest` and a class {stem}: XCTestCase with test methods, or `import Testing` and @Test \
         functions (in a @Suite type when they share a name with another file's). Jin finds a test's file by the type or \
         free function that declares it: declare each XCTestCase class, @Suite type or free @Test function in one file \
         only, and name the class after the file ({stem})."
    ));
    steps
}
