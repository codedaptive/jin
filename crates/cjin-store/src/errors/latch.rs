use super::Unusable;
use std::sync::Mutex;

#[derive(Debug)]
pub(super) enum Kind {
    Fault,
    Budget,
}

#[derive(Debug, Default)]
pub struct Latch {
    pub(super) state: Mutex<Option<(Unusable, Kind)>>,
}
