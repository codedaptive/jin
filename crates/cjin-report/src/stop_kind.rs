#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopKind {
    Told,
    Bound,
    NotProven,
    Listing,
    Failed,
    Disputed,
}
