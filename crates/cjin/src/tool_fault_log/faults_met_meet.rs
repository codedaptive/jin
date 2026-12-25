use super::{FaultMet, FaultsMet};
use std::sync::PoisonError;

impl FaultsMet {
    pub(crate) fn meet(&self, fault: FaultMet) {
        let mut faults = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let place = faults.iter().position(|known| {
            known.tool == fault.tool && known.reason == fault.reason && known.subject == fault.subject
        });
        match place {
            Some(place) => faults[place].met = faults[place].met.min(fault.met),
            None => faults.push(fault),
        }
    }
}
