use cjin_store::{classify_outcome, Observed, Unusable};
use std::collections::{BTreeMap, HashMap, HashSet};

pub fn unread_records(
    test: &str,
    observations: &HashMap<(String, String), Observed>,
    keyless: Option<&[(String, String)]>,
    output: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> Result<Vec<(String, String)>, String> {
    let histories: BTreeMap<_, _> = observations.iter()
        .filter_map(|((name, key), observed)| (name == test).then_some((key, observed))).collect();
    let mut unread = Vec::new();
    for observed in histories.into_values() {
        let records = match observed {
            Observed::Missing(history) => {
                unread.extend(history.unread.iter().rev().cloned());
                &history.readable
            }
            Observed::Read(records) => records,
        };
        for record in records.iter().rev() {
            let read = classify_outcome(record.outcome.clone(), || output(&record.id))
                .and_then(|_| if record.outcome == "fail" { output(&record.id).map(drop) } else { Ok(()) });
            if let Err(reason) = read {
                if Unusable::of(&reason).is_some() {
                    return Err(reason);
                }
                unread.push((record.id.clone(), reason));
            }
        }
    }
    unread.extend(keyless.unwrap_or_default().iter().rev().cloned());
    let mut seen = HashSet::new();
    unread.retain(|pair| seen.insert(pair.clone()));
    Ok(unread)
}

#[cfg(test)]
#[path = "unread_records_tests.rs"]
mod tests;
