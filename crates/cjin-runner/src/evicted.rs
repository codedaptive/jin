use std::time::SystemTime;

pub fn evicted(made: &[(String, SystemTime)], keep: usize) -> Vec<String> {
    let mut ordered: Vec<_> = made.iter().map(|(name, time)| (time, name)).collect();
    ordered.sort_unstable();
    ordered.truncate(ordered.len().saturating_sub(keep));
    let mut names: Vec<_> = ordered.into_iter().map(|(_, name)| name.clone()).collect();
    names.sort_unstable();
    names
}

#[cfg(test)]
#[path = "evicted_tests.rs"]
mod tests;
