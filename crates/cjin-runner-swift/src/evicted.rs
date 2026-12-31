use std::time::SystemTime;

pub(crate) fn evicted(caches: &[(String, SystemTime)], keep: usize) -> Vec<String> {
    caches.iter().skip(keep).map(|(name, _)| name.clone()).collect()
}

#[cfg(test)]
#[path = "evicted_tests.rs"]
mod tests;
