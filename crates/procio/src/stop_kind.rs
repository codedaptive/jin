#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopKind {
    Refused,
    Ended,
    Bound,
    PassedOver,
}
