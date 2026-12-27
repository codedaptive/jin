#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopCause {
    Told,
    Hung,
    OverLimit,
    Bound,
}
