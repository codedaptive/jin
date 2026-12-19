use cjin_rows::skip;
use crate::Observation;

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
    for observation in seen {
        match skip(&observation.outcome, || output(&observation.id)) {
            Ok(true) => continue,
            Ok(false) => results.push(observation),
            Err(e) if crate::Unusable::of(&e.to_string()).is_some() => return Err(e),
            Err(_) => return Ok(Counted::Missing(observation.id.clone())),
        }
    }
    Ok(Counted::Kept(results))
}

#[cfg(test)]
#[path = "counted_tests.rs"]
mod tests;
