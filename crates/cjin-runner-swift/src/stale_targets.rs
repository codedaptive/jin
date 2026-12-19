use crate::Record;

pub(crate) fn stale_targets(cached: &Record, now: &Record) -> Vec<(String, String)> {
    let changed = cached.manifest != now.manifest || cached.resolved != now.resolved;
    cached.targets.iter().filter(|(name, old)| {
        changed || now.targets.get(*name).is_none_or(|new| old.files != new.files)
    }).map(|(name, old)| (name.clone(), old.module.clone())).collect()
}

#[cfg(test)]
#[path = "stale_targets_tests.rs"]
mod tests;
