use crate::missing_reads::MissingReads;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_procedure::Runners as _;
use cjin_rows::{RowSource, WT};
use cjin_ting::Ting;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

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
        let call = StoreCall::new();
        with_store(&ctx, OpenMode::ReadOnly, &call, &mut |db| {
            let reads = MissingReads::new(db, &call);
            let events = |_| (Default::default(), false);
            let runners = crate::runners::Runners::new(&ctx, &reads, &events, &ting, 1, true);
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
            for file in &files {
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
        })
    })();
    match answer {
        Ok(tests) => {
            let text = if json_out {
                format!("{}\n", json!({"version": 1, "tests": tests}))
            } else {
                tests.iter().map(|t| {
                    format!(
                        "{} {} {}\n",
                        t["file"].as_str().unwrap_or(""),
                        t["outcome"].as_str().unwrap_or(""),
                        t["test"].as_str().unwrap_or("")
                    )
                }).collect::<String>()
            };
            crate::answer::answer(&text, 0)
        }
        Err(e) => super::problem(Default::default(), &e, false, true),
    }
}
