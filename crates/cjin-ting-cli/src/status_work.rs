#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StatusWork {
    Busy,
    Idle,
    Failed,
}
