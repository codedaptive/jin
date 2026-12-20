use super::file_reads::FileReads;
use super::level_filter::level_filter;
use super::not_known::NotKnown;
use super::read_files::read_files;
use super::stored_place::stored_place;
use super::tests_for_said::tests_for_said;
use super::unkept::unkept;
use crate::missing_reads::MissingReads;
use crate::store_call::{CallKind, StoreCall};
use crate::on_unusable::OnUnusable;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_nodes::Tree;
use cjin_procedure::Declared;
use cjin_rows::{RowSource, WT};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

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
    let call = StoreCall::new(CallKind::TestsFor);
    with_store(&ctx, OpenMode::ReadOnly, &call, OnUnusable::Refuse, &mut |db| {
        let rows: Vec<_> = files.iter().map(|file| {
            let row = ctx.evaluator.now(WT, file.trim_start_matches("./"));
            (row.name, row.hash)
        }).collect();
        let ting = cjin_ting_cli::CliTing::from_env(&ctx.repo.top);
        let reads = MissingReads::new(db, &call);
        let events = |_| (Default::default(), false);
        let runners = crate::runners::Runners::new(&ctx, &ctx.evaluator, &reads, &events, &ting, 1, true);
        let mut placements = BTreeMap::new();
        let mut observations = BTreeMap::new();
        let FileReads { stored, not_known } = read_files(db, &rows, &call, &mut |entries| {
            let mut fresh = Vec::new();
            for (test, _) in entries {
                if placements.contains_key(test) {
                    continue;
                }
                let place = stored_place(&config.runners, &runners, test)?;
                if call.unusable() {
                    return Ok(());
                }
                fresh.push(test.clone());
                placements.insert(test.clone(), place);
            }
            if !fresh.is_empty() {
                observations.extend(db.observations_of(&fresh)?);
            }
            Ok(())
        })?;
        let ids: BTreeSet<_> = stored.iter().map(|(_, test, _)| test).collect();
        let count = ids.len();
        let known: BTreeMap<_, _> = ids.into_iter().filter_map(|test| {
            placements.remove(test)?.map(|place| (test.clone(), place))
        }).collect();
        let paths: BTreeSet<_> = known.values().map(|(file, _)| file.clone()).collect();
        let mut declared = BTreeMap::new();
        for (path, declaration) in super::declared_now::declared_now(&ctx.repo.top, &paths, &config.levels)? {
            match declaration {
                Declared::Listed(level) => { declared.insert(path, level); }
                Declared::Unlisted(word) => eprintln!("{}", super::unlisted_line::unlisted_line(&path, &word, &config.levels)),
                Declared::Undeclared => {}
            }
        }
        let paths: Vec<_> = paths.into_iter().collect();
        let tree = Tree::build(&config.levels, &config.zones, &paths);
        let mut kept = BTreeSet::new();
        let tests: Vec<_> = stored.iter().filter_map(|(file, test, key)| {
            let (path, product) = known.get(test)?;
            let levels = file_levels(&tree, declared.get(path).map(String::as_str), path, *product, config.levels.first());
            if levels.is_empty() || !keep(&levels) {
                return None;
            }
            kept.insert((file.clone(), test.clone()));
            let newest = observations.get(&(test.clone(), key.clone())).and_then(|o| o.last().cloned());
            let (id, outcome) = newest.map_or((String::new(), "none".to_string()), |o| (o.id, o.outcome));
            Some(json!({"test": test, "file": file, "level": levels[0], "levels": levels,
                "result_id": id, "outcome": outcome, "time": 0}))
        }).collect();
        let placed: BTreeSet<_> = known.into_keys().collect();
        let excluded = unkept(&stored, &placed, &kept);
        let ordered = named_order(&rows, not_known, excluded);
        let ceiling = level.or_else(|| config.levels.last().map(String::as_str)).unwrap_or_default();
        Ok(tests_for_said(&tests, &ordered, count - placed.len(), json, ceiling, call.store_absent()))
    })
}

fn named_order(rows: &[(String, String)], unread: Vec<NotKnown>, excluded: Vec<NotKnown>) -> Vec<NotKnown> {
    let mut reasons: BTreeMap<_, _> = unread.into_iter().chain(excluded).map(|e| (e.path, e.reason)).collect();
    rows.iter().filter_map(|(path, _)| {
        reasons.remove(path).map(|reason| NotKnown { path: path.clone(), reason })
    }).collect()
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
