use crate::answer_of::answer_of;
use cjin_store::{Counted, Observed};
use std::collections::HashMap;

pub fn clearable_keys(
    test: &str,
    observations: &HashMap<(String, String), Observed>,
    output: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> Result<Vec<String>, String> {
    let mut keys = Vec::new();
    for ((t, key), obs) in observations {
        if t != test {
            continue;
        }
        let Observed::Read(obs) = obs else { continue };
        let Counted::Kept(kept) = cjin_store::counted(obs.iter(), |id| output(id))? else {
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
