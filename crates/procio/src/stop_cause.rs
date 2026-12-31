#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StopCause {
    Told,
    Hung,
    OverLimit,
}
