use super::ask::Ask;
use super::not_known_reason::Reason;
use super::read_files::read_files;
use super::tests_for_said::tests_for_said;
use super::unkept::unkept;
use crate::store_call::StoreCall;
use cjin_store::{counted, Counted, Observations, Paths};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet, HashMap};

type Place<'a> = dyn FnMut(&str) -> Result<Option<(String, bool)>, String> + 'a;
type Levels<'a> = dyn FnMut(&BTreeMap<String, (String, bool)>) -> Result<BTreeMap<String, Vec<String>>, String> + 'a;

fn included<'a>(levels: Option<&'a [String]>, ask: &Ask<'_>) -> Result<&'a [String], Reason> {
    match levels {
        None => Err(Reason::Unplaced),
        Some([]) => Err(Reason::NoLevel),
        Some(words) if ask.level.is_some() && !(ask.keep)(words) => Err(Reason::Level),
        Some(words) => Ok(words),
    }
}

pub(super) fn tests_for_answer(
    paths: &dyn Paths,
    observations: &dyn Observations,
    rows: &[(String, String)],
    call: &StoreCall,
    place: &mut Place<'_>,
    levels: &mut Levels<'_>,
    ask: &Ask<'_>,
) -> Result<(String, Vec<String>), String> {
    let mut places = BTreeMap::new();
    let mut observed = HashMap::new();
    let files = read_files(paths, rows, call, &mut |entries| {
        let mut fresh = Vec::new();
        for (test, _) in entries {
            if places.contains_key(test) {
                continue;
            }
            let placement = place(test)?;
            if call.unusable() {
                return Ok(());
            }
            places.insert(test.clone(), placement);
            fresh.push(test.clone());
        }
        if fresh.is_empty() {
            return Ok(());
        }
        for (pair, history) in observations.observations_of(&fresh)? {
            let result = match counted(&history, |id| observations.output_for(id))? {
                Counted::Kept(results) => {
                    let Some(&row) = results.last() else { continue };
                    Ok(row.clone())
                }
                Counted::Missing(_) => Err(Reason::Unreadable),
            };
            observed.insert(pair, result);
        }
        Ok(())
    })?;
    let ids: BTreeSet<_> = files.stored.iter().map(|(_, test, _)| test).collect();
    let known: BTreeMap<_, _> = ids.iter().filter_map(|&test| {
        places.remove(test).flatten().map(|placement| (test.clone(), placement))
    }).collect();
    let by_test = levels(&known)?;
    let mut kept = BTreeSet::new();
    let mut causes = BTreeMap::new();
    let mut tests = Vec::new();
    for (file, test, key) in &files.stored {
        let pair = (file.clone(), test.clone());
        let (id, outcome) = match observed.get(&(test.clone(), key.clone())) {
            Some(Err(reason)) => {
                causes.insert(pair, *reason);
                continue;
            }
            Some(Ok(row)) => (row.id.as_str(), row.outcome.as_str()),
            None => ("", "none"),
        };
        let words = match included(by_test.get(test).map(Vec::as_slice), ask) {
            Ok(words) => words,
            Err(cause) => {
                causes.insert(pair, cause);
                continue;
            }
        };
        kept.insert(pair);
        tests.push(json!({"test": test, "file": file, "level": words[0], "levels": words,
            "result_id": id, "outcome": outcome, "time": 0}));
    }
    let excluded = unkept(&files.stored, &causes, &kept);
    let mut reasons: HashMap<_, _> = files.not_known.into_iter().chain(excluded)
        .map(|entry| (entry.path.clone(), entry)).collect();
    let not_known: Vec<_> = rows.iter().filter_map(|(name, _)| reasons.remove(name)).collect();
    let mut unplaced = ids;
    unplaced.retain(|test| !known.contains_key(*test));
    let unreadable = unreadable_in_listed(&causes, &kept, &mut unplaced);
    let mut tests_not_known: Vec<_> = unplaced.into_iter().map(|test| (test.clone(), Reason::Unplaced))
        .chain(unreadable.into_iter().map(|test| (test.clone(), Reason::Unreadable))).collect();
    tests_not_known.sort();
    Ok(tests_for_said(
        &tests, &not_known, &tests_not_known,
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
