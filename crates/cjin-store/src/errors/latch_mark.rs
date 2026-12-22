use super::{latch_kind::Kind, Latch, Unusable};

impl Latch {
    pub fn mark(&self, fault: Unusable) -> Unusable {
        let mut state = self.lock();
        if let Some((first, Kind::Fault)) = &*state {
            return first.clone();
        }
        *state = Some((fault.clone(), Kind::Fault));
        fault
    }
}

#[cfg(test)]
#[path = "latch_mark_tests.rs"]
mod tests;
