use crate::{classify_outcome, Observation, StoredOutcome};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Counted<'a> {
    Kept(Vec<&'a Observation>),
    Missing(String),
}

pub fn counted<'a, E: std::fmt::Display>(
    seen: impl IntoIterator<Item = &'a Observation>,
    output: impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<Counted<'a>, E> {
    let mut results = Vec::new();
    let mut pending: Vec<_> = seen.into_iter().collect();
    while let Some(observation) = pending.pop() {
        match classify_outcome(observation.outcome.clone(), || output(&observation.id)) {
            Ok(StoredOutcome::Skip) => continue,
            Ok(_) => results.push(observation),
            Err(e) if crate::Unusable::of(&e.to_string()).is_some() => return Err(e),
            Err(_) if results.is_empty() => return Ok(Counted::Missing(observation.id.clone())),
            Err(_) => continue,
        }
    }
    results.reverse();
    Ok(Counted::Kept(results))
}

#[cfg(test)]
#[path = "counted_tests.rs"]
mod tests;
