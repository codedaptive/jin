use crate::{classify_outcome, Observation, StoredOutcome};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Counted<'a> {
    Kept {
        kept: Vec<&'a Observation>,
        unread: Vec<(String, String)>,
    },
    Missing(Vec<(String, String)>),
    Skipped(&'a Observation),
}

pub fn counted<'a, E: std::fmt::Display>(
    seen: impl IntoIterator<Item = &'a Observation>,
    output: impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<Counted<'a>, E> {
    let mut kept = Vec::new();
    let mut unread = Vec::new();
    let mut skips = Vec::new();
    let mut pending: Vec<_> = seen.into_iter().collect();
    pending.sort_by_key(|observation| observation.time);
    while let Some(observation) = pending.pop() {
        let text = match output(&observation.id) {
            Ok(Some(text)) => text,
            Ok(None) => continue,
            Err(e) if crate::Unusable::of(&e.to_string()).is_some() => return Err(e),
            Err(e) => {
                unread.push((observation, e.to_string()));
                continue;
            }
        };
        match classify_outcome(observation.outcome.clone(), || Ok::<_, E>([text]))? {
            StoredOutcome::Skip => skips.push(observation),
            _ => kept.push(observation),
        }
    }
    let newest_skip = skips.into_iter().min_by(|a, b| b.time.cmp(&a.time).then_with(|| a.id.cmp(&b.id)));
    if let Some(skip) = newest_skip {
        kept.retain(|observation| observation.outcome != "pass" || observation.time > skip.time);
    }
    unread.sort_by(|(a, _), (b, _)| b.time.cmp(&a.time).then_with(|| a.id.cmp(&b.id)));
    let missing = unread.first().is_some_and(|(damaged, _)| kept.first().is_none_or(|newest| newest.time <= damaged.time));
    let unread: Vec<_> = unread.into_iter().map(|(observation, reason)| (observation.id.clone(), reason)).collect();
    if missing {
        return Ok(Counted::Missing(unread));
    }
    if let Some(skip) = newest_skip.filter(|_| kept.is_empty()) {
        return Ok(Counted::Skipped(skip));
    }
    kept.reverse();
    Ok(Counted::Kept { kept, unread })
}

#[cfg(test)]
#[path = "counted_tests.rs"]
mod tests;
