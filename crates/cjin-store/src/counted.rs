use cjin_rows::skip;
use crate::Observation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Counted<'a> {
    Kept(Vec<&'a Observation>, Vec<String>),
    Missing(String, Vec<String>),
}

pub fn counted<'a, E: std::fmt::Display>(
    seen: impl IntoIterator<Item = &'a Observation>,
    output: impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<Counted<'a>, E> {
    let mut results = Vec::new();
    let mut unreadable = Vec::new();
    let mut missing = None;
    let mut pending: Vec<_> = seen.into_iter().collect();
    while let Some(observation) = pending.pop() {
        match skip(&observation.outcome, || output(&observation.id)) {
            Ok(true) => continue,
            Ok(false) => results.push(observation),
            Err(e) if crate::Unusable::of(&e.to_string()).is_some() => return Err(e),
            Err(_) => {
                unreadable.push(observation.id.clone());
                if results.is_empty() && missing.is_none() {
                    missing = Some(observation.id.clone());
                }
            }
        }
    }
    unreadable.reverse();
    if let Some(id) = missing {
        return Ok(Counted::Missing(id, unreadable));
    }
    results.reverse();
    Ok(Counted::Kept(results, unreadable))
}

#[cfg(test)]
#[path = "counted_tests.rs"]
mod tests;
