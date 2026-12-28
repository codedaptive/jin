use cjin_discovery::MissingStore;
use cjin_store::{Receipt, Recorded};
use std::collections::HashMap;

pub(crate) fn missing_result(missing: &MissingStore, receipt: &Receipt) -> Option<String> {
    if receipt.tests.is_empty() {
        return None;
    }
    let tests: Vec<_> = receipt.tests.iter().map(|held| held.test.clone()).collect();
    let Some(observations) = missing.observations_checked(&tests) else {
        return Some("the store cannot be used, so the results it holds cannot be checked".into());
    };
    let stored: HashMap<_, _> = observations.iter().flat_map(|((test, _), records)| {
        records.iter().map(move |record| {
            let id = match record {
                Recorded::Read(read) => read.id.as_str(),
                Recorded::Damaged(damaged) => damaged.id.as_str(),
            };
            ((test, id), record)
        })
    }).collect();
    for held in receipt.tests.iter().filter(|held| !held.result.is_empty()) {
        match stored.get(&(&held.test, held.result.as_str())).or_else(|| {
            stored.get(&(&held.test, "")).filter(|record| matches!(record, Recorded::Damaged(_)))
        }) {
            Some(Recorded::Read(_)) => {}
            Some(Recorded::Damaged(_)) => return Some(format!("the result it holds for {} cannot be read", held.test)),
            None => return Some(format!("the result it holds for {} is no longer stored", held.test)),
        }
    }
    None
}
