use super::{OwnWrite, Written};

pub fn own_write_unchanged(record: &OwnWrite, written: Option<Written>, hash: &str) -> Option<bool> {
    let written = written.filter(|w| w.changed <= record.ended)?;
    Some(hash == record.hash && written.mode == record.mode && hash != cjin_rows::ABSENT && !cjin_rows::never_equal(hash))
}

#[cfg(test)]
#[path = "own_write_unchanged_tests.rs"]
mod tests;
