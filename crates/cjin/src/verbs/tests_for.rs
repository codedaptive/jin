use super::level_filter::level_filter;
use super::read_files::read_files;
use super::stored_place::stored_place;
use super::tests_for_said::tests_for_said;
use super::unkept::unkept;
use crate::missing_reads::MissingReads;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_nodes::Tree;
use cjin_procedure::Declared;
use cjin_rows::{RowSource, WT};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub(crate) fn tests_for(args: &[String]) -> i32 {
    let json_out = args.iter().any(|a| a == "--json");
    let level = args.iter().position(|a| a == "--level").map(|at| args.get(at + 1).cloned().unwrap_or_default());
    let files: Vec<_> = args.iter().enumerate()
        .filter(|(at, a)| !a.starts_with("--") && !(*at > 0 && args[at - 1] == "--level")).map(|(_, a)| a).collect();
    match lookup(&files, level.as_deref(), json_out) {
        Ok((text, lines)) => {
            for line in lines {
                eprintln!("{line}");
            }
            crate::answer::answer(&text, 0)
        }
        Err(e) => super::problem(Default::default(), &e, json_out, true),
    }
}

fn lookup(files: &[&String], level: Option<&str>, json: bool) -> Result<(String, Vec<String>), String> {
    let ctx = crate::context::open_context(false)?;
    let config = &ctx.config;
    let keep = level_filter(&config.levels, level)?;
    let call = StoreCall::new();
    with_store(&ctx, OpenMode::ReadOnly, &call, &mut |db| {
        let rows: Vec<_> = files.iter().map(|file| {
            let row = ctx.evaluator.now(WT, file.trim_start_matches("./"));
            (row.name, row.hash)
        }).collect();
        let ting = cjin_ting_cli::CliTing::from_env(&ctx.repo.top);
        let reads = MissingReads::new(db, &call);
        let events = |_| (Default::default(), false);
        let runners = crate::runners::Runners::new(&ctx, &ctx.evaluator, &reads, &events, &ting, 1, true);
        let mut places = BTreeMap::new();
        let mut observations = HashMap::new();
        let files = read_files(db, &rows, &call, &mut |entries| {
            let mut fresh = Vec::new();
            for (test, _) in entries {
                if places.contains_key(test) {
                    continue;
                }
                let place = stored_place(&config.runners, &runners, test)?;
                if call.unusable() {
                    return Ok(());
                }
                places.insert(test.clone(), place);
                fresh.push(test.clone());
            }
            if !fresh.is_empty() {
                observations.extend(db.observations_of(&fresh)?);
            }
            Ok(())
        })?;
        let ids: BTreeSet<_> = files.stored.iter().map(|(_, test, _)| test).collect();
        let known: BTreeMap<_, _> = ids.iter().filter_map(|&test| {
            places.remove(test).flatten().map(|place| (test.clone(), place))
        }).collect();
        let unplaced = ids.len() - known.len();
        let mut kept = BTreeSet::new();
        let paths: BTreeSet<_> = known.values().map(|(file, _)| file.clone()).collect();
        let declared = declarations(&ctx.repo.top, &paths, &config.levels)?;
        let paths: Vec<_> = paths.into_iter().collect();
        let tree = Tree::build(&config.levels, &config.zones, &paths);
        let mut tests = Vec::new();
        for (file, test, key) in &files.stored {
            let Some((path, product)) = known.get(test) else { continue };
            let levels = file_levels(&tree, declared.get(path).map(String::as_str), path, *product, config.levels.first());
            if levels.is_empty() || !keep(&levels) {
                continue;
            }
            kept.insert((file.clone(), test.clone()));
            let newest = observations.get(&(test.clone(), key.clone())).and_then(|o| o.last());
            let (id, outcome) = newest.map_or(("", "none"), |o| (o.id.as_str(), o.outcome.as_str()));
            tests.push(json!({"test": test, "file": file, "level": levels[0], "levels": levels,
                "result_id": id, "outcome": outcome, "time": 0}));
        }
        let excluded = unkept(&files.stored, &known.into_keys().collect(), &kept);
        let mut reasons: HashMap<_, _> = files.not_known.into_iter().chain(excluded)
            .map(|entry| (entry.path.clone(), entry)).collect();
        let not_known: Vec<_> = rows.iter().filter_map(|(name, _)| reasons.remove(name)).collect();
        let word = level.or_else(|| config.levels.last().map(String::as_str)).unwrap_or_default();
        Ok(tests_for_said(&tests, &not_known, unplaced, json, word, call.store_absent()))
    })
}

fn declarations(top: &std::path::Path, paths: &BTreeSet<String>, levels: &[String]) -> Result<BTreeMap<String, String>, String> {
    let mut declared = BTreeMap::new();
    for (path, declaration) in super::declared_now::declared_now(top, paths, levels)? {
        match declaration {
            Declared::Listed(level) => { declared.insert(path, level); }
            Declared::Unlisted(word) => eprintln!("{}", super::unlisted_line::unlisted_line(&path, &word, levels)),
            Declared::Undeclared => {}
        }
    }
    Ok(declared)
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
