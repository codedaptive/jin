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
        "swift" => steps.push(format!(
            "Keep it in a test target's folder (Tests/<Target>/ in a Swift package; {folder}/ now), import XCTest or \
             Testing, and write test methods in an XCTestCase subclass or @Test functions."
        )),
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
