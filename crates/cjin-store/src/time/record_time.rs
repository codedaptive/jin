#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RecordTime {
    At(i64),
    Unreadable,
}

#[cfg(test)]
#[path = "record_time_tests.rs"]
mod tests;
