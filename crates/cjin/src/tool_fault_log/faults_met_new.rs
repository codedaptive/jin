use super::FaultsMet;
use std::sync::Mutex;

impl FaultsMet {
    pub(crate) const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }
}
