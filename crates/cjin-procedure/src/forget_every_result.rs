use cjin_store::{Observations, RegistrationIndex};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn forget_every_result<S: RegistrationIndex + Observations + ?Sized>(
    store: &S, tests: &[String],
) -> Result<(), String> {
    let registrations = store.registrations_of(tests).map_err(|e| format!("4:{e}"))?;
    let mut keys_of: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (test, entries) in registrations.by_test {
        keys_of.entry(test).or_default().extend(entries.into_keys());
    }
    for (test, entries) in registrations.missing {
        keys_of.entry(test).or_default().extend(entries.into_keys());
    }
    let all: Vec<(String, Vec<String>)> = keys_of.into_iter()
        .map(|(test, keys)| (test, keys.into_iter().collect()))
        .collect();
    if all.is_empty() {
        return Ok(());
    }
    store.forget_passes(&all).map_err(|e| format!("4:{e}"))?;
    for (test, keys) in &all {
        store.forget_test(test, keys, None).map_err(|e| format!("4:{e}"))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "forget_every_result_tests.rs"]
mod tests;
