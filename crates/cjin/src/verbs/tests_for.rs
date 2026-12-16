//! `cjin tests-for`: the tests registered on files, for other tools (Ting's blast radius).

use ccsrv_db::OpenMode;
use cjin_evaluator::Evaluator;
use cjin_repo_git::open_repo;
use cjin_rows::{RowSource, WT};
use cjin_store::*;
use cjin_store_db::open_store;
use cjin_ting::Ting;
use serde_json::json;

/// Prints the tests whose stored results were recorded with each file at its current bytes (read, or built from), with
/// the newest outcome of each, reading only those tests' history from the database opened read-only. `jin.toml` is
/// read as every verb reads it: one with no levels, or in Jin 1's form, is refused. With `--level <word>`, only the
/// tests of that level and every level below it: each test file's declared level as Ting says it, a test written in
/// product code at the lowest level, a test whose file declares no level never. `--json` prints `{"version": 1,
/// "tests": [{"test", "file", "level", "result_id", "outcome", "time"}]}`.
pub(crate) fn tests_for(args: &[String]) -> i32 {
    let json_out = args.iter().any(|a| a == "--json");
    let level = args.iter().position(|a| a == "--level").map(|at| args.get(at + 1).cloned().unwrap_or_default());
    let files: Vec<&String> = args.iter().enumerate()
        .filter(|(at, a)| !a.starts_with("--") && !(*at > 0 && args[at - 1] == "--level")).map(|(_, a)| a).collect();
    let answer = (|| -> Result<Vec<serde_json::Value>, String> {
        let repo = open_repo(&std::env::current_dir().map_err(|e| e.to_string())?)?;
        let config = crate::context::load_config(&repo.top)?;
        let levels = match &level {
            Some(word) => {
                let Some(at) = config.levels.iter().position(|l| l == word) else {
                    return Err(format!("3:--level takes one of jin.toml's levels ({}), not {word:?}.", config.levels.join(", ")));
                };
                Some(config.levels[..=at].to_vec())
            }
            None => None,
        };
        let declared: std::collections::BTreeMap<String, Option<String>> = match &levels {
            Some(_) => cjin_ting_cli::CliTing::from_env(&repo.top).test_files().map_err(|e| format!("3:{e}"))?
                .into_iter().map(|f| (f.path, f.level)).collect(),
            None => Default::default(),
        };
        let level_of = |test: &str| -> Option<String> {
            let case = config.runners.iter().find_map(|runner| cjin_cases::TestCase::parse(test, runner))?;
            match declared.get(&case.file()) {
                Some(level) => level.clone(),
                None if matches!(&case.kind, cjin_cases::TestKind::Cargo { kind, .. } if kind == "unit" || kind == "bin" || kind == "doc") => config.levels.first().cloned(),
                None => None,
            }
        };
        let db = open_store(&crate::context::state_folder()?, &repo.id, OpenMode::ReadOnly)?;
        let evaluator = Evaluator::new(&repo.top);
        let mut tests = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for file in files {
            let row = evaluator.now(WT, file.trim_start_matches("./"));
            for (test, key) in db.tests_for_paths(&row.name, Some(&row.hash))? {
                if !seen.insert((row.name.clone(), test.clone())) {
                    continue;
                }
                let level = levels.as_ref().map(|_| level_of(&test));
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
