use super::level_filter::level_filter;
use ccsrv_db::OpenMode;
use cjin_cases::{TestCase, TestKind};
use cjin_nodes::Tree;
use cjin_procedure::Runners as _;
use cjin_rows::{RowSource, WT};
use cjin_store::*;
use cjin_store_db::open_store;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn tests_for(args: &[String]) -> i32 {
    let json_out = args.iter().any(|a| a == "--json");
    let level = args.iter().position(|a| a == "--level").map(|at| args.get(at + 1).cloned().unwrap_or_default());
    let files = args.iter().enumerate()
        .filter(|(at, a)| !a.starts_with("--") && !(*at > 0 && args[at - 1] == "--level")).map(|(_, a)| a);
    match lookup(files, level.as_deref()) {
        Ok((tests, unknown)) => {
            match unknown {
                0 => {}
                1 => eprintln!("1 test left out: its file is not known until a prove stores it."),
                n => eprintln!("{n} tests left out: their files are not known until a prove stores them."),
            }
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

fn lookup<'a>(files: impl Iterator<Item = &'a String>, level: Option<&str>) -> Result<(Vec<Value>, usize), String> {
    let ctx = crate::context::open_context(false)?;
    let config = &ctx.config;
    let keep = level_filter(&config.levels, level)?;
    let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::ReadOnly)?;
    let mut stored = Vec::new();
    let mut seen = BTreeSet::new();
    for file in files {
        let row = ctx.evaluator.now(WT, file.trim_start_matches("./"));
        for (test, key) in db.tests_for_paths(&row.name, Some(&row.hash))? {
            if seen.insert((row.name.clone(), test.clone())) {
                stored.push((row.name.clone(), test, key));
            }
        }
    }
    if stored.is_empty() {
        return Ok((Vec::new(), 0));
    }
    let ting = cjin_ting_cli::CliTing::from_env(&ctx.repo.top);
    let events = |_| (Default::default(), false);
    let runners = crate::runners::Runners::new(&ctx, &db, &events, &ting, 1, true);
    let locate = |test: &str| -> Result<Option<(String, bool)>, String> {
        let Some((runner, case)) = config.runners.iter().find_map(|r| Some((r, TestCase::parse(test, r)?))) else {
            return Ok(None);
        };
        let kind = runners.runner(&runner.kind);
        let file: String = match kind.stored_file_of(&case)? {
            Some(path) if !path.ends_with('/') => path,
            _ => return Ok(None),
        };
        let product = match &case.kind {
            TestKind::Cargo { kind: k, .. } if k == "doc" => true,
            TestKind::Cargo { kind: k, .. } if k == "unit" || k == "bin" => !kind.is_test_module(&file),
            _ => false,
        };
        Ok(Some((file, product)))
    };
    let mut known = BTreeMap::new();
    let mut declared = BTreeMap::new();
    let ids = stored.iter().map(|(_, test, _)| test).collect::<BTreeSet<_>>();
    let count = ids.len();
    for test in ids {
        let Some((file, product)) = locate(test)? else { continue };
        declared.entry(file.clone()).or_insert_with(|| {
            std::fs::read(ctx.repo.top.join(&file)).ok()
                .and_then(|bytes| cjin_procedure::declared_level(&bytes))
                .filter(|word| config.levels.contains(word))
        });
        known.insert(test.clone(), (file, product));
    }
    let tree = Tree::build(&config.levels, &config.zones, &declared.keys().cloned().collect::<Vec<_>>());
    let mut tests = Vec::new();
    for (file, test, key) in stored {
        let Some((path, product)) = known.get(&test) else { continue };
        let levels = file_levels(&tree, declared[path].as_deref(), path, *product, config.levels.first());
        if levels.is_empty() || !keep(&levels) {
            continue;
        }
        let observations = db.observations_of(std::slice::from_ref(&test))?;
        let newest = observations.get(&(test.clone(), key)).and_then(|o| o.last().cloned());
        let (id, outcome) = newest.map_or((String::new(), "none".to_string()), |o| (o.id, o.outcome));
        tests.push(json!({"test": test, "file": file, "level": levels[0], "levels": levels,
            "result_id": id, "outcome": outcome, "time": 0}));
    }
    Ok((tests, count - known.len()))
}

fn file_levels(
    tree: &Tree,
    word: Option<&str>,
    path: &str,
    product: bool,
    lowest: Option<&String>,
) -> Vec<String> {
    if product && word.is_none() {
        return lowest.into_iter().cloned().collect();
    }
    let zone = cjin_nodes::zone_of(tree, path);
    let mut levels: Vec<String> = cjin_nodes::effective_levels(tree, word, zone.as_deref())
        .into_iter().map(|(_, word)| word).collect();
    levels.dedup();
    levels
}
