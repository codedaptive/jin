use super::level_filter::level_filter;
use super::stored_place::stored_place;
use crate::context::Context;
use crate::missing_reads::MissingReads;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_nodes::Tree;
use cjin_procedure::Declared;
use cjin_report::Report;
use cjin_rows::{RowSource, WT};
use cjin_store::{Counted, Observed};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};

pub(crate) fn tests_for(args: &[String]) -> i32 {
    let json_out = args.iter().any(|a| a == "--json");
    let level = args.iter().position(|a| a == "--level").map(|at| args.get(at + 1).cloned().unwrap_or_default());
    let files: Vec<_> = args.iter().enumerate()
        .filter(|(at, a)| !a.starts_with("--") && !(*at > 0 && args[at - 1] == "--level")).map(|(_, a)| a).collect();
    let call = StoreCall::new();
    match lookup(&files, level.as_deref(), &call) {
        Ok((tests, unknown)) => {
            match unknown {
                0 => {}
                1 => eprintln!("1 test left out: its file is not known until a prove stores it."),
                n => eprintln!("{n} tests left out: their files are not known until a prove stores them."),
            }
            let text = if json_out {
                format!("{}\n", tests_json(&tests))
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
        Err(e) => super::problem(Report::default(), &e, json_out, true),
    }
}

fn tests_json(tests: &[Value]) -> Value {
    json!({"version": 1, "tests": tests, "set_aside": null})
}

fn lookup(files: &[&String], level: Option<&str>, call: &StoreCall) -> Result<(Vec<Value>, usize), String> {
    lookup_in(crate::context::open_context(false)?, files, level, call)
}

fn lookup_in(ctx: Context, files: &[&String], level: Option<&str>, call: &StoreCall) -> Result<(Vec<Value>, usize), String> {
    let config = &ctx.config;
    let keep = level_filter(&config.levels, level)?;
    if !files.is_empty() {
        ctx.evaluator.set_up()?;
    }
    with_store(&ctx, OpenMode::ReadOnly, call,&mut |db| {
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
        let reads = MissingReads::new(db, call, OpenMode::ReadOnly);
        let events = |_| (Default::default(), false);
        let runners = crate::runners::Runners::new(&ctx, &ctx.evaluator, &reads, &events, None, true);
        let mut known = BTreeMap::new();
        let ids = stored.iter().map(|(_, test, _)| test).collect::<BTreeSet<_>>();
        let count = ids.len();
        for test in ids {
            let Some((file, product)) = stored_place(&config.runners, &runners, test)? else { continue };
            known.insert(test.clone(), (file, product));
        }
        if known.is_empty() {
            return Ok((Vec::new(), count));
        }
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
        let mut tests = Vec::new();
        let mut named = HashSet::new();
        for (file, test, key) in stored {
            let Some((path, product)) = known.get(&test) else { continue };
            let levels = file_levels(&tree, declared.get(path).map(String::as_str), path, *product, config.levels.first());
            if levels.is_empty() || !keep(&levels) {
                continue;
            }
            let observations = db.observations_of(std::slice::from_ref(&test))?;
            let registrations = || db.registrations_of(std::slice::from_ref(&test));
            let output = |id: &str| db.output_for(id);
            let record = |id: &str| db.observation_of(id);
            let (newest, why) = match observations.get(&(test.clone(), key.clone())) {
                Some(Observed::Read(rows)) => match super::live_counted::live_counted(rows, output)? {
                    Counted::Kept { kept, .. } => (kept.last().copied(), String::new()),
                    Counted::Missing(pairs) => {
                        let regs = registrations()?;
                        let registration = super::lost_reason::lost_reason(&regs, &test, &key, &[], rows, output, record)?;
                        (None, super::unread_reasons::unread_reasons(&pairs, registration, &mut named, record)?)
                    }
                },
                Some(Observed::Missing(history)) => (None, super::missing_newest::missing_newest(
                    &test, &key, history, &mut named, output, record, registrations,
                )?),
                None => (None, String::new()),
            };
            if !why.is_empty() {
                call.newest_missing(&test, &why);
            }
            let (id, outcome) = newest.map_or((String::new(), "none".into()), |o| (o.id.clone(), o.outcome.clone()));
            tests.push(json!({"test": test, "file": file, "level": levels[0], "levels": levels,
                "result_id": id, "outcome": outcome, "time": 0}));
        }
        Ok((tests, count - known.len()))
    })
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

#[cfg(test)]
#[path = "tests_for_tests.rs"]
mod tests;
