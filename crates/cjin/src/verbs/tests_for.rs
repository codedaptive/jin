//! `cjin tests-for`: the tests registered on files, for other tools (Ting's blast radius).

use ccsrv_db::OpenMode;
use cjin_evaluator::Evaluator;
use cjin_repo_git::open_repo;
use cjin_rows::{RowSource, WT};
use cjin_store::*;
use cjin_store_db::open_store;
use serde_json::json;

/// Prints the tests registered on each file at its current hash, with their newest outcome, reading only those
/// tests' history from the database opened read-only. `--json` prints `{"version": 1, "tests": [{"test", "file", "result_id", "outcome", "time"}]}`.
pub(crate) fn tests_for(args: &[String]) -> i32 {
    let json_out = args.iter().any(|a| a == "--json");
    let files: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let answer = (|| -> Result<Vec<serde_json::Value>, String> {
        let repo = open_repo(&std::env::current_dir().map_err(|e| e.to_string())?)?;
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
                let observations = db.observations_of(std::slice::from_ref(&test))?;
                let newest = observations.get(&(test.clone(), key)).and_then(|o| o.last().cloned());
                let (id, outcome) = newest.map_or((String::new(), "none".to_string()), |o| (o.id, o.outcome));
                tests.push(json!({"test": test, "file": row.name, "result_id": id, "outcome": outcome, "time": 0}));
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
        Err(e) => super::problem(Default::default(), &e, false, false),
    }
}
