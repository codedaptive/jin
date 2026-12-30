#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LatestDuration {
    Measured(i64),
    Unmeasured,
    Tied,
}
