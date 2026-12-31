#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Seen {
    NoIndex,
    Unreadable,
    Building,
    Stale,
    StaleIncomplete,
    IncompleteIdle,
    Failed,
    Complete,
    Unknown,
}
