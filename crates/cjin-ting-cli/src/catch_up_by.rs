#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CatchUpBy {
    Sync,
    Index,
}
