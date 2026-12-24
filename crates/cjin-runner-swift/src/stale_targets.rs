use crate::Record;

pub(crate) fn stale_targets(cached: &Record, now: &Record) -> Vec<(String, String)> {
    let changed = !crate::same_manifest::same_manifest(&cached.manifest, &now.manifest)
        || !crate::same_manifest::same_manifest(&cached.resolved, &now.resolved);
    cached.targets.iter().filter(|(name, old)| {
        changed || now.targets.get(*name).is_none_or(|new| {
            old.files != new.files || old.files.values().any(|hash| cjin_rows::never_equal(hash))
        })
    }).map(|(name, old)| (name.clone(), old.module.clone())).collect()
}

#[cfg(test)]
#[path = "stale_targets_tests.rs"]
mod tests;
