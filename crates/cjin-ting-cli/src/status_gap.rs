#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StatusGap {
    Read,
    Late,
    Unread,
    UnknownState,
    Settled,
}
