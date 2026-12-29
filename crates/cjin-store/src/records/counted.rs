use crate::records::newest_skip::newest_skip;
use crate::{classify_outcome, Counted, Observation, StoredOutcome};

pub fn counted<'a, E: std::fmt::Display>(
    name: &str,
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
        match classify_outcome(None, observation.outcome.clone(), name, || Ok::<_, E>([text]))? {
            StoredOutcome::Skip => skips.push(observation),
            _ => kept.push(observation),
        }
    }
    let skipped = newest_skip(skips);
    if let Some(skip) = skipped {
        kept.retain(|observation| observation.outcome != "pass" || observation.time > skip.time);
    }
    unread.sort_by(|(a, _), (b, _)| b.time.cmp(&a.time).then_with(|| a.id.cmp(&b.id)));
    let missing = unread.first().is_some_and(|(damaged, _)| kept.first().is_none_or(|newest| newest.time <= damaged.time));
    let unread: Vec<_> = unread.into_iter().map(|(observation, reason)| (observation.id.clone(), reason)).collect();
    if missing {
        return Ok(Counted::Missing(unread));
    }
    if let Some(skip) = skipped.filter(|_| kept.is_empty()) {
        return Ok(Counted::Skipped(skip));
    }
    kept.sort_by(|a, b| a.time.cmp(&b.time).then_with(|| b.id.cmp(&a.id)));
    Ok(Counted::Kept { kept, unread })
}

#[cfg(test)]
#[path = "counted_tests.rs"]
mod tests;
