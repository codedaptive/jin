use crate::held::Held;
use cjin_store::{Observed, Unusable};
use std::collections::HashMap;

pub(crate) fn held_observations(observed: Result<HashMap<(String, String), Observed>, String>) -> Result<Held, String> {
    let mut held = Held::default();
    let entries = match observed {
        Ok(entries) => entries,
        Err(e) if Unusable::of(&e).is_some() => return Ok(held),
        Err(e) => return Err(e),
    };
    for (key, entry) in entries {
        match entry {
            Observed::Read(rows) => {
                held.read.insert(key, rows);
            }
            Observed::Missing(reason) => {
                let first = held.missing.entry(key.0).or_insert_with(|| reason.clone());
                if reason < *first {
                    *first = reason;
                }
            }
        }
    }
    Ok(held)
}

#[cfg(test)]
#[path = "held_observations_tests.rs"]
mod tests;
