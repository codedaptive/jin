use super::{latch_kind::Kind, Unusable};
use std::sync::Mutex;

#[derive(Debug, Default)]
pub struct Latch {
    pub(super) state: Mutex<Option<(Unusable, Kind)>>,
}
