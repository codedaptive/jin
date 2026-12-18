use super::level_filter::level_filter;
use ccsrv_db::OpenMode;
use cjin_cases::{TestCase, TestKind};
use cjin_nodes::Tree;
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
    let files = args.iter().enumerate()
        .filter(|(at, a)| !a.starts_with("--") && !(*at > 0 && args[at - 1] == "--level")).map(|(_, a)| a);
    match lookup(files, level.as_deref()) {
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

fn lookup<'a>(files: impl Iterator<Item = &'a String>, level: Option<&str>) -> Result<Vec<Value>, String> {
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
        return Ok(Vec::new());
    }
    let ting = cjin_ting_cli::CliTing::from_env(&ctx.repo.top);
    let mut declared = BTreeMap::new();
    for file in ting.test_files().map_err(crate::ting_refusal::ting_refusal)? {
        declared.insert(file.path, file.level.filter(|word| config.levels.contains(word)));
    }
    let tree = Tree::build(&config.levels, &config.zones, &declared.keys().cloned().collect::<Vec<_>>());
    let events = |_| (Default::default(), false);
    let runners = crate::runners::Runners::new(&ctx, &db, &events, &ting, 1, true);
    let levels_of = |test: &str| -> Result<Vec<String>, String> {
        let Some((runner, case)) = config.runners.iter().find_map(|r| Some((r, TestCase::parse(test, r)?))) else {
            return Ok(Vec::new());
        };
        let kind = runners.runner(&runner.kind);
        let path = kind.file_of(&case)?;
        let product = match &case.kind {
            TestKind::Cargo { kind: k, .. } if k == "doc" => true,
            TestKind::Cargo { kind: k, .. } if k == "unit" || k == "bin" => !kind.is_test_module(&path),
            _ => false,
        };
        Ok(file_levels(&tree, &declared, &path, product, config.levels.first()))
    };
    let mut tests = Vec::new();
    for (file, test, key) in stored {
        let levels = levels_of(&test)?;
        if levels.is_empty() || !keep(&levels) {
            continue;
        }
        let observations = db.observations_of(std::slice::from_ref(&test))?;
        let newest = observations.get(&(test.clone(), key)).and_then(|o| o.last().cloned());
        let (id, outcome) = newest.map_or((String::new(), "none".to_string()), |o| (o.id, o.outcome));
        tests.push(json!({"test": test, "file": file, "level": levels[0], "levels": levels,
            "result_id": id, "outcome": outcome, "time": 0}));
    }
    Ok(tests)
}

fn file_levels(
    tree: &Tree,
    declared: &BTreeMap<String, Option<String>>,
    file: &str,
    product: bool,
    lowest: Option<&String>,
) -> Vec<String> {
    let (path, word) = if let Some(folder) = file.strip_suffix('/') {
        let shared: BTreeSet<_> = declared.iter().filter(|(f, _)| cjin_cases::path_within(folder, f))
            .filter_map(|(_, level)| level.as_ref()).collect();
        match shared.len() {
            0 => (folder, None),
            1 => return shared.into_iter().cloned().collect(),
            _ => return Vec::new(),
        }
    } else {
        (file, declared.get(file).and_then(Option::as_deref))
    };
    if product && word.is_none() {
        return lowest.into_iter().cloned().collect();
    }
    let zone = cjin_nodes::zone_of(tree, path);
    let mut levels: Vec<String> = cjin_nodes::effective_levels(tree, word, zone.as_deref())
        .into_iter().map(|(_, word)| word).collect();
    levels.dedup();
    levels
}
