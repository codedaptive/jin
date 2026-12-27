#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StopKind {
    Told,
    Bound,
    NotProven,
    Listing,
    Failed,
    Disputed,
    PassedOver,
}
