use super::ask::Ask;
use super::file_reads::FileReads;
use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use super::read_files::read_files;
use super::tests_for_said::tests_for_said;
use super::unkept::unkept;
use crate::store_call::StoreCall;
use cjin_store::{counted, Counted, Observations, Paths};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

type Placement = (String, bool);
type Known = BTreeMap<String, Placement>;
type Levels = BTreeMap<String, Vec<String>>;

pub(super) fn tests_for_answer(
    paths: &dyn Paths,
    observations: &dyn Observations,
    rows: &[(String, String)],
    call: &StoreCall,
    budget_passed: &dyn Fn() -> bool,
    place: &mut dyn FnMut(&str) -> Result<Option<Placement>, String>,
    levels: &mut dyn FnMut(&Known) -> Result<Levels, String>,
    ask: &Ask<'_>,
) -> Result<(String, Vec<String>), String> {
    let mut placements = BTreeMap::new();
    let mut histories = BTreeMap::new();
    let mut results = BTreeMap::new();
    let FileReads { stored, not_known } = read_files(paths, rows, call, budget_passed, &mut |entries| {
        let mut fresh = Vec::new();
        for (test, _) in entries {
            if placements.contains_key(test) {
                continue;
            }
            let placement = place(test)?;
            if call.unusable() {
                return Ok(());
            }
            placements.insert(test.clone(), placement);
            fresh.push(test.clone());
        }
        if !fresh.is_empty() {
            histories.extend(observations.observations_of(&fresh)?);
        }
        for pair in entries {
            if results.contains_key(pair) {
                continue;
            }
            let rows = histories.get(pair).into_iter().flatten();
            let result = match counted(rows, |id| observations.output_for(id))? {
                Counted::Kept(kept) => Ok(kept.last().map_or_else(
                    || (String::new(), String::from("none")),
                    |row| (row.id.clone(), row.outcome.clone()),
                )),
                Counted::Missing(_) => Err(Reason::Unreadable),
            };
            results.insert(pair.clone(), result);
        }
        Ok(())
    })?;
    let ids: BTreeSet<_> = stored.iter().map(|(_, test, _)| test).collect();
    let known: BTreeMap<_, _> = ids.iter().filter_map(|&test| {
        placements.remove(test)?.map(|place| (test.clone(), place))
    }).collect();
    let by_test = levels(&known)?;
    let mut causes = BTreeMap::new();
    let mut kept = BTreeSet::new();
    let tests: Vec<_> = stored.iter().filter_map(|(file, test, key)| {
        let pair = (file.clone(), test.clone());
        let cause = match (&results[&(test.clone(), key.clone())], by_test.get(test)) {
            (Err(reason), _) => *reason,
            (_, None) => Reason::Unplaced,
            (_, Some(words)) if words.is_empty() => Reason::NoLevel,
            (_, Some(words)) if ask.level.is_some() && !(ask.keep)(words) => Reason::Level,
            (Ok((id, outcome)), Some(words)) => {
                kept.insert(pair);
                return Some(json!({"test": test, "file": file, "level": words[0], "levels": words,
                    "result_id": id, "outcome": outcome, "time": 0}));
            }
        };
        causes.insert(pair, cause);
        None
    }).collect();
    let ordered = named_order(rows, not_known, unkept(&stored, &causes, &kept));
    let mut unplaced = ids;
    unplaced.retain(|test| !known.contains_key(*test));
    let unreadable = unreadable_in_listed(&causes, &kept, &mut unplaced);
    let mut tests_not_known: Vec<_> = unplaced.into_iter().map(|test| (test.clone(), Reason::Unplaced))
        .chain(unreadable.into_iter().map(|test| (test.clone(), Reason::Unreadable))).collect();
    tests_not_known.sort();
    Ok(tests_for_said(
        &tests, &ordered, &tests_not_known,
        ask.json, ask.level, call.store_absent(),
    ))
}

fn unreadable_in_listed<'a>(
    causes: &'a BTreeMap<(String, String), Reason>,
    kept: &BTreeSet<(String, String)>,
    unplaced: &mut BTreeSet<&String>,
) -> BTreeSet<&'a String> {
    let (listed, names): (BTreeSet<_>, BTreeSet<_>) = kept.iter().map(|(file, test)| (file, test)).unzip();
    let mut unreadable = BTreeSet::new();
    for ((file, test), reason) in causes {
        if *reason == Reason::Unreadable && listed.contains(file) && !names.contains(test) {
            unreadable.insert(test);
        }
    }
    for test in &unreadable {
        unplaced.remove(*test);
    }
    unreadable
}

fn named_order(rows: &[(String, String)], unread: Vec<NotKnown>, excluded: Vec<NotKnown>) -> Vec<NotKnown> {
    let mut reasons: BTreeMap<_, _> = unread.into_iter().chain(excluded).map(|e| (e.path, e.reason)).collect();
    rows.iter().filter_map(|(path, _)| {
        reasons.remove(path).map(|reason| NotKnown { path: path.clone(), reason })
    }).collect()
}
