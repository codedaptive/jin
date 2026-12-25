use crate::{classify_outcome, Observation, StoredOutcome};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Counted<'a> {
    Kept {
        kept: Vec<&'a Observation>,
        unread: Vec<(String, String)>,
    },
    Missing(Vec<(String, String)>),
}

pub fn counted<'a, E: std::fmt::Display>(
    seen: impl IntoIterator<Item = &'a Observation>,
    output: impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<Counted<'a>, E> {
    let mut kept = Vec::new();
    let mut unread = Vec::new();
    let mut pending: Vec<_> = seen.into_iter().collect();
    while let Some(observation) = pending.pop() {
        match classify_outcome(observation.outcome.clone(), || output(&observation.id)) {
            Ok(StoredOutcome::Skip) => continue,
            Ok(_) if unread.is_empty() || !kept.is_empty() => kept.push(observation),
            Ok(_) => continue,
            Err(e) if crate::Unusable::of(&e.to_string()).is_some() => return Err(e),
            Err(e) => unread.push((observation, e.to_string())),
        }
    }
    unread.sort_by(|(a, _), (b, _)| b.time.cmp(&a.time).then_with(|| a.id.cmp(&b.id)));
    let unread: Vec<_> = unread.into_iter().map(|(observation, reason)| (observation.id.clone(), reason)).collect();
    if kept.is_empty() && !unread.is_empty() {
        return Ok(Counted::Missing(unread));
    }
    kept.reverse();
    Ok(Counted::Kept { kept, unread })
}

#[cfg(test)]
#[path = "counted_tests.rs"]
mod tests;
