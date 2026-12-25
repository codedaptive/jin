use super::OwnWrite;
use std::time::SystemTime;

pub fn own_write_unchanged(record: &OwnWrite, started: SystemTime, hash: &str, mode: Option<u32>) -> Option<bool> {
    (record.ended < started).then(|| {
        hash == record.hash && mode == Some(record.mode) && hash != cjin_rows::ABSENT && !cjin_rows::never_equal(hash)
    })
}

#[cfg(test)]
#[path = "own_write_unchanged_tests.rs"]
mod tests;
