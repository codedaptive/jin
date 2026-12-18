//! `cjin tests-for`: the tests registered on files, for other tools (Ting's blast radius).

use ccsrv_db::OpenMode;
use cjin_procedure::Runners as _;
use cjin_rows::{RowSource, WT};
use cjin_store::*;
use cjin_store_db::open_store;
use cjin_ting::Ting;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

/// Prints the tests whose stored results were recorded with each file at its current bytes (read, or built from), with
/// the newest outcome of each, reading only those tests' history from the database opened read-only. `jin.toml` is
/// read as every verb reads it: one with no levels, or in Jin 1's form, is refused. With `--level <word>`, only the
/// tests of that level and every level below it: the declared level, as Ting says it, of the file the runner last
/// placed the test in (never a file guessed from its id), a test written in product code at the lowest level, a test
/// Ting could not place at the level its target's declared test files share (ruling 81), a test whose file declares
/// no level never. `--json` prints `{"version": 1,
/// "tests": [{"test", "file", "level", "result_id", "outcome", "time"}]}`.
pub(crate) fn tests_for(args: &[String]) -> i32 {
    let json_out = args.iter().any(|a| a == "--json");
    let level = args.iter().position(|a| a == "--level").map(|at| args.get(at + 1).cloned().unwrap_or_default());
    let files: Vec<&String> = args.iter().enumerate()
        .filter(|(at, a)| !a.starts_with("--") && !(*at > 0 && args[at - 1] == "--level")).map(|(_, a)| a).collect();
    let answer = (|| -> Result<Vec<serde_json::Value>, String> {
        let ctx = crate::context::open_context(false)?;
        let config = &ctx.config;
        let levels = match &level {
            Some(word) => {
                let Some(at) = config.levels.iter().position(|l| l == word) else {
                    return Err(format!("3:--level takes one of jin.toml's levels ({}), not {word:?}.", config.levels.join(", ")));
                };
                Some(config.levels[..=at].to_vec())
            }
            None => None,
        };
        let ting = cjin_ting_cli::CliTing::from_env(&ctx.repo.top);
        let declared: BTreeMap<String, Option<String>> = match &levels {
            Some(_) => ting.test_files().map_err(crate::ting_refusal::ting_refusal)?.into_iter().map(|f| (f.path, f.level)).collect(),
            None => Default::default(),
        };
        let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::ReadOnly)?;
        let events = |_| (Default::default(), false);
        let runners = crate::runners::Runners::new(&ctx, &db, &events, &ting, 1, true);
        let level_of = |test: &str| -> Result<Option<String>, String> {
            let Some((runner, case)) = config.runners.iter().find_map(|r| Some((r, cjin_cases::TestCase::parse(test, r)?))) else { return Ok(None) };
            let kind = runners.runner(&runner.kind);
            let file = kind.file_of(&case)?;
            let product = matches!(&case.kind, cjin_cases::TestKind::Cargo { kind: k, .. } if k == "doc")
                || matches!(&case.kind, cjin_cases::TestKind::Cargo { kind: k, .. } if k == "unit" || k == "bin") && !kind.is_test_module(&file);
            let lowest = || product.then(|| config.levels.first().cloned()).flatten();
            if let Some(folder) = file.strip_suffix('/') {
                let shared: BTreeSet<&String> = declared.iter().filter(|(f, _)| cjin_cases::path_within(folder, f)).filter_map(|(_, l)| l.as_ref()).collect();
                return Ok(match shared.into_iter().collect::<Vec<_>>().as_slice() {
                    [one] => Some((*one).clone()),
                    [] => lowest(),
                    _ => None,
                });
            }
            Ok(match declared.get(&file) {
                Some(level) => level.clone(),
                None => lowest(),
            })
        };
        let evaluator = &ctx.evaluator;
        let mut tests = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for file in files {
            let row = evaluator.now(WT, file.trim_start_matches("./"));
            for (test, key) in db.tests_for_paths(&row.name, Some(&row.hash))? {
                if !seen.insert((row.name.clone(), test.clone())) {
                    continue;
                }
                let level = match &levels {
                    Some(_) => Some(level_of(&test)?),
                    None => None,
                };
                if let (Some(wanted), Some(found)) = (&levels, &level) {
                    if !found.as_ref().is_some_and(|l| wanted.contains(l)) {
                        continue;
                    }
                }
                let observations = db.observations_of(std::slice::from_ref(&test))?;
                let newest = observations.get(&(test.clone(), key)).and_then(|o| o.last().cloned());
                let (id, outcome) = newest.map_or((String::new(), "none".to_string()), |o| (o.id, o.outcome));
                tests.push(json!({"test": test, "file": row.name, "level": level.flatten(), "result_id": id, "outcome": outcome, "time": 0}));
            }
        }
        Ok(tests)
    })();
    match answer {
        Ok(tests) => {
            if json_out {
                println!("{}", json!({"version": 1, "tests": tests}));
            } else {
                for t in &tests {
                    println!(
                        "{} {} {}",
                        t["file"].as_str().unwrap_or(""),
                        t["outcome"].as_str().unwrap_or(""),
                        t["test"].as_str().unwrap_or("")
                    );
                }
            }
            0
        }
        Err(e) => super::problem(Default::default(), &e, false, true),
    }
}
