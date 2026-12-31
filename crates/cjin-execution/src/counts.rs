use super::stat::Stat;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn counts(stat: Stat, started: SystemTime) -> bool {
    match stat {
        Stat::Gone | Stat::Unreadable | Stat::Untimed => true,
        Stat::At(changed) => {
            changed >= started.checked_sub(cjin_rows::change_margin(changed)).unwrap_or(UNIX_EPOCH)
        }
    }
}

#[cfg(test)]
#[path = "counts_tests.rs"]
mod tests;
