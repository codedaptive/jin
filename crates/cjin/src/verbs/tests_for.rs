use super::answers_for::answers_for;
use super::file_levels::file_levels;
use super::file_outcome::file_outcome;
use super::level_filter::level_filter;
use super::stored_place::stored_place;
use super::test_line::test_line;
use crate::context::Context;
use crate::missing_reads::MissingReads;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_nodes::Tree;
use cjin_procedure::Declared;
use cjin_report::Report;
use cjin_rows::{RowSource, WT};
use cjin_runner::RunFault;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};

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
                tests.iter().map(test_line).collect::<String>()
            };
            crate::answer::answer(&text, 0)
        }
        Err(e) => super::problem(Report::default(), &e, json_out, true, &|_| {}),
    }
}

fn tests_json(tests: &[Value]) -> Value {
    json!({"version": 1, "tests": tests, "set_aside": null})
}

fn lookup(files: &[&String], level: Option<&str>, call: &StoreCall) -> Result<(Vec<Value>, usize), RunFault> {
    lookup_in(crate::context::open_context(false)?, files, level, call)
}

type Known = BTreeMap<String, (String, bool)>;

fn placements<'a>(
    db: &dyn cjin_store::Store,
    configs: &[cjin_cases::RunnerConfig],
    runners: &dyn cjin_procedure::Runners,
    tests: impl Iterator<Item = &'a str>,
) -> Result<(Known, usize), String> {
    let mut known = Known::new();
    let mut left_out = 0;
    for test in tests.collect::<BTreeSet<_>>() {
        if let Some(place) = stored_place(db, configs, runners, test)? {
            known.insert(test.to_owned(), place);
        } else {
            left_out += 1;
        }
    }
    Ok((known, left_out))
}

fn lookup_in(ctx: Context, files: &[&String], level: Option<&str>, call: &StoreCall) -> Result<(Vec<Value>, usize), RunFault> {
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
            if !seen.insert(row.name.clone()) {
                continue;
            }
            let mut reached = BTreeMap::<_, Vec<_>>::new();
            for (test, key) in db.tests_for_paths(&row.name, Some(&row.hash))? {
                reached.entry(test).or_default().push(key);
            }
            stored.extend(reached.into_iter().map(|(test, keys)| (row.name.clone(), test, keys)));
        }
        if stored.is_empty() {
            return Ok((Vec::new(), 0));
        }
        let reads = MissingReads::new(db, call, OpenMode::ReadOnly);
        let events = |_| cjin_rows::WatchedChanges::default();
        let runners = crate::runners::Runners::new(&ctx, &ctx.evaluator, &reads, &events, None, true, crate::look_permit::look_permit());
        let (known, left_out) = placements(db, &config.runners, &runners, stored.iter().map(|(_, test, _)| test.as_str()))?;
        if known.is_empty() {
            return Ok((Vec::new(), left_out));
        }
        let paths: BTreeSet<_> = known.values().map(|(file, _)| file.clone()).collect();
        let mut declared = BTreeMap::new();
        let (declarations, unreadable) = super::declared_now::declared_now(&ctx.repo.top, &paths, &config.levels)?;
        for path in &unreadable {
            let tests = super::unreadable_tests::unreadable_tests(db, &config.runners,
                &|test| super::stored_placement::stored_placement(db, &config.runners, &runners, test), &known, path)?;
            eprintln!("{}", cjin_report::unreadable_line(&super::unreadable_kind_of::unreadable_kind_of(path, &BTreeSet::new()), path, &tests));
        }
        for (path, declaration) in declarations {
            match declaration {
                Declared::Listed(level) => { declared.insert(path, level); }
                Declared::Unlisted(word) => eprintln!("{}", super::unlisted_line::unlisted_line(&path, &word, &config.levels)),
                Declared::Undeclared => {}
            }
        }
        let paths: Vec<_> = paths.into_iter().collect();
        let tree = Tree::build(&config.levels, &config.zones, &paths);
        let mut tests = Vec::new();
        let mut keys = HashMap::<_, Vec<_>>::new();
        for (_, test, reached) in &stored {
            keys.entry(test).or_default().extend(reached.iter().map(String::as_str));
        }
        let mut answers = HashMap::new();
        for (file, test, reached) in &stored {
            let Some((path, product)) = known.get(test) else { continue };
            let levels = file_levels(&tree, declared.get(path).map(String::as_str), path, *product, config.levels.first());
            if levels.is_empty() || !keep(&levels) {
                continue;
            }
            if let Some(keys) = keys.remove(test) {
                answers.insert(test, answers_for(db, call, test, keys)?);
            }
            let found = &answers[test];
            let (id, outcome, reason) = file_outcome(reached.iter().map(|key| &found[key].0))
                .unwrap_or_else(|| (String::new(), "none".into(), None));
            tests.push(json!({"test": test, "file": file, "level": levels[0], "levels": levels,
                "result_id": id, "outcome": outcome, "reason": reason.map(|reason| reason.to_string()), "time": 0}));
        }
        Ok((tests, left_out))
    })
}

#[cfg(test)]
#[path = "tests_for_tests.rs"]
mod tests;
