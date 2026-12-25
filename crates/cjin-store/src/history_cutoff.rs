pub fn history_cutoff<T: Ord>(oldest_kept: Option<T>, pruning: Option<T>) -> Option<T> {
    oldest_kept.into_iter().chain(pruning).min()
}

#[cfg(test)]
#[path = "history_cutoff_tests.rs"]
mod tests;
