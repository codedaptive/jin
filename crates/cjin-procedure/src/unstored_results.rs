use cjin_discovery::MissingStore;
use cjin_store::{Receipt, Recorded};
use std::collections::HashMap;

pub(crate) fn unstored_results(missing: &MissingStore, receipt: &Receipt) -> Option<Vec<(String, bool)>> {
    if receipt.tests.is_empty() {
        return Some(Vec::new());
    }
    let tests: Vec<_> = receipt.tests.iter().map(|held| held.test.clone()).collect();
    let observations = missing.observations_checked(&tests)?;
    let stored: HashMap<_, _> = observations.iter().flat_map(|((test, _), records)| {
        records.iter().map(move |record| {
            let id = match record {
                Recorded::Read(read) => read.id.as_str(),
                Recorded::Damaged(damaged) => damaged.id.as_str(),
            };
            ((test, id), record)
        })
    }).collect();
    Some(receipt.tests.iter().filter(|held| !held.result.is_empty()).filter_map(|held| {
        match stored.get(&(&held.test, held.result.as_str())).or_else(|| {
            stored.get(&(&held.test, "")).filter(|record| matches!(record, Recorded::Damaged(_)))
        }) {
            Some(Recorded::Read(_)) => None,
            Some(Recorded::Damaged(_)) => Some((held.test.clone(), false)),
            None => Some((held.test.clone(), true)),
        }
    }).collect())
}
