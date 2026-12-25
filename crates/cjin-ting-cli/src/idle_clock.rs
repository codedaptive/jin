use std::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct IdleClock {
    pub(crate) asked: Option<Instant>,
    pub(crate) work_seen: bool,
}
