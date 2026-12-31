use crate::answer_of::answer_of;
use cjin_store::{counted, Counted, Recorded};
use std::collections::{BTreeSet, HashMap};

pub fn clearable_keys(
    test: &str,
    observations: &HashMap<(String, String), Vec<Recorded>>,
    unreadable_inputs: Option<&BTreeSet<String>>,
    output: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> Result<Vec<String>, String> {
    let mut keys = Vec::new();
    for ((t, key), seen) in observations {
        if t != test || key.is_empty() {
            continue;
        }
        let lost = unreadable_inputs.is_some_and(|keys| keys.contains(key));
        let rows = cjin_store::clearing(seen, lost, output)?;
        let Counted::Kept { kept, .. } = counted(test, rows, output)? else {
            continue;
        };
        if answer_of(&kept).is_some_and(|a| matches!(a.outcome.as_str(), "error" | "disputed")) {
            keys.push(key.clone());
        }
    }
    keys.sort();
    Ok(keys)
}

#[cfg(test)]
#[path = "clearable_keys_tests.rs"]
mod tests;
