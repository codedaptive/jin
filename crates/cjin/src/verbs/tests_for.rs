use ccsrv_db::OpenMode;
use cjin_procedure::Runners as _;
use cjin_rows::{RowSource, WT};
use cjin_store::*;
use cjin_store_db::open_store;
use cjin_ting::Ting;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn tests_for(args: &[String]) -> i32 {
    let json_out = args.iter().any(|a| a == "--json");
    let level = args.iter().position(|a| a == "--level").map(|at| args.get(at + 1).cloned().unwrap_or_default());
    let files: Vec<&String> = args.iter().enumerate()
        .filter(|(at, a)| !a.starts_with("--") && !(*at > 0 && args[at - 1] == "--level")).map(|(_, a)| a).collect();
    let answer = (|| -> Result<Vec<serde_json::Value>, String> {
        let ctx = crate::context::open_context(false)?;
        let config = &ctx.config;
        let ting = cjin_ting_cli::CliTing::from_env(&ctx.repo.top);
        let mut declared = BTreeMap::new();
        let filter = match &level {
            Some(word) => {
                let Some(at) = config.levels.iter().position(|l| l == word) else {
                    return Err(format!("3:--level takes one of jin.toml's levels ({}), not {word:?}.", config.levels.join(", ")));
                };
                for file in ting.test_files().map_err(crate::ting_refusal::ting_refusal)? {
                    declared.insert(file.path, file.level.filter(|word| config.levels.contains(word)));
                }
                let tree = cjin_nodes::Tree::build(&config.levels, &config.zones, &declared.keys().cloned().collect::<Vec<_>>());
                Some((&config.levels[..=at], tree))
            }
            None => None,
        };
        let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::ReadOnly)?;
        let events = |_| (Default::default(), false);
        let runners = crate::runners::Runners::new(&ctx, &db, &events, &ting, 1, true);
        let level_of = |test: &str, tree: &cjin_nodes::Tree| -> Result<Value, String> {
            let Some((runner, case)) = config.runners.iter().find_map(|r| Some((r, cjin_cases::TestCase::parse(test, r)?))) else { return Ok(Value::Null) };
            let kind = runners.runner(&runner.kind);
            let file = kind.file_of(&case)?;
            let product = matches!(&case.kind, cjin_cases::TestKind::Cargo { kind: k, .. } if k == "doc")
                || matches!(&case.kind, cjin_cases::TestKind::Cargo { kind: k, .. } if k == "unit" || k == "bin") && !kind.is_test_module(&file);
            if let Some(folder) = file.strip_suffix('/') {
                let shared: BTreeSet<&String> = declared.iter().filter(|(f, _)| cjin_cases::path_within(folder, f)).filter_map(|(_, l)| l.as_ref()).collect();
                return Ok(match shared.into_iter().collect::<Vec<_>>().as_slice() {
                    [one] => json!(one),
                    [] if product => json!(config.levels.first()),
                    _ => Value::Null,
                });
            }
            if let Some(Some(word)) = declared.get(&file) {
                return Ok(json!(word));
            }
            if product {
                return Ok(json!(config.levels.first()));
            }
            Ok(Value::Array(cjin_nodes::undeclared_levels(tree, cjin_nodes::zone_of(tree, &file).as_deref())
                .into_iter().map(|(_, word)| Value::String(word)).collect()))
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
                let level = match &filter {
                    Some((levels, tree)) => {
                        let found = level_of(&test, tree)?;
                        let words = match &found {
                            Value::Array(words) => words.as_slice(),
                            _ => std::slice::from_ref(&found),
                        };
                        if !words.iter().filter_map(Value::as_str).any(|word| levels.iter().any(|l| l == word)) {
                            continue;
                        }
                        found
                    }
                    None => Value::Null,
                };
                let observations = db.observations_of(std::slice::from_ref(&test))?;
                let newest = observations.get(&(test.clone(), key)).and_then(|o| o.last().cloned());
                let (id, outcome) = newest.map_or((String::new(), "none".to_string()), |o| (o.id, o.outcome));
                tests.push(json!({"test": test, "file": row.name, "level": level, "result_id": id, "outcome": outcome, "time": 0}));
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
