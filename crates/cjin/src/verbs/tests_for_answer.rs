use super::ask::Ask;
use super::file_reads::FileReads;
use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use super::read_files::read_files;
use super::tests_for_said::tests_for_said;
use super::unkept::unkept;
use crate::store_call::StoreCall;
use cjin_store::{Observation, Observations, Paths};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

type Placement = (String, bool);
type Known = BTreeMap<String, Placement>;
type Levels = BTreeMap<String, Vec<String>>;
type Results = BTreeMap<(String, String), Option<Observation>>;

pub(super) fn tests_for_answer(
    paths: &dyn Paths,
    observations: &dyn Observations,
    rows: &[(String, String)],
    call: &StoreCall,
    place: &mut dyn FnMut(&str) -> Result<Option<Placement>, String>,
    levels: &mut dyn FnMut(&Known) -> Result<Levels, String>,
    ask: &Ask<'_>,
) -> Result<(String, Vec<String>), String> {
    let mut placements = BTreeMap::new();
    let mut results = Results::new();
    let FileReads { stored, not_known } = read_files(paths, rows, call, &mut |entries| {
        for (test, _) in entries {
            if placements.contains_key(test) {
                continue;
            }
            let placement = place(test)?;
            if call.unusable() {
                return Ok(());
            }
            placements.insert(test.clone(), placement);
        }
        read_results(observations, entries, &mut results)
    })?;
    let ids: BTreeSet<_> = stored.iter().map(|(_, test, _)| test).collect();
    let count = ids.len();
    let known: BTreeMap<_, _> = ids.into_iter().filter_map(|test| {
        placements.remove(test)?.map(|place| (test.clone(), place))
    }).collect();
    let by_test = levels(&known)?;
    let mut causes = BTreeMap::new();
    let mut kept = BTreeSet::new();
    let tests: Vec<_> = stored.iter().filter_map(|(file, test, key)| {
        let pair = (file.clone(), test.clone());
        let cause = match by_test.get(test) {
            None => Reason::Unplaced,
            Some(words) if words.is_empty() => Reason::NoLevel,
            Some(words) if ask.level.is_some() && !(ask.keep)(words) => Reason::Level,
            Some(words) => {
                kept.insert(pair);
                let newest = results.get(&(test.clone(), key.clone())).and_then(Option::as_ref);
                let (id, outcome) = newest.map_or(("", "none"), |o| (o.id.as_str(), o.outcome.as_str()));
                return Some(json!({"test": test, "file": file, "level": words[0], "levels": words,
                    "result_id": id, "outcome": outcome, "time": 0}));
            }
        };
        causes.insert(pair, cause);
        None
    }).collect();
    let ordered = named_order(rows, not_known, unkept(&stored, &causes, &kept));
    Ok(tests_for_said(&tests, &ordered, count - known.len(), ask.json, ask.level, call.store_absent()))
}

fn read_results(
    observations: &dyn Observations,
    entries: &[(String, String)],
    results: &mut Results,
) -> Result<(), String> {
    let pending: Vec<_> = entries.iter().filter(|pair| !results.contains_key(*pair)).collect();
    if pending.is_empty() {
        return Ok(());
    }
    let fresh: Vec<_> = pending.iter().map(|(test, _)| test.clone()).collect();
    let mut histories = observations.observations_of(&fresh)?;
    for pair in pending {
        let mut newest = None;
        for row in histories.remove(pair).into_iter().flatten().rev() {
            if !cjin_rows::skip(&row.outcome, || observations.output_for(&row.id))? {
                newest = Some(row);
                break;
            }
        }
        results.insert(pair.clone(), newest);
    }
    Ok(())
}

fn named_order(rows: &[(String, String)], unread: Vec<NotKnown>, excluded: Vec<NotKnown>) -> Vec<NotKnown> {
    let mut reasons: BTreeMap<_, _> = unread.into_iter().chain(excluded).map(|e| (e.path, e.reason)).collect();
    rows.iter().filter_map(|(path, _)| {
        reasons.remove(path).map(|reason| NotKnown { path: path.clone(), reason })
    }).collect()
}
