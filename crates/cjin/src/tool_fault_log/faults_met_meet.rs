use super::{FaultMet, FaultsMet};
use std::sync::PoisonError;

impl FaultsMet {
    pub(crate) fn meet(&self, fault: FaultMet) {
        let mut faults = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match faults.iter_mut().find(|known| known.tool == fault.tool && known.reason == fault.reason) {
            Some(known) if fault.met < known.met => *known = fault,
            Some(_) => {}
            None => faults.push(fault),
        }
    }
}
