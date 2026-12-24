use super::StoreCall;
use cjin_report::set_aside_line;
use cjin_store::SetAside;

impl StoreCall {
    pub(crate) fn found_set_aside(&self, set_aside: &SetAside) {
        let earlier = self.set_aside.lock().unwrap_or_else(|e| e.into_inner()).replace(set_aside.clone());
        if earlier.is_none() {
            (self.say)(&set_aside_line(&set_aside.old, &set_aside.new));
        }
    }
}

#[cfg(test)]
#[path = "found_set_aside_tests.rs"]
mod tests;
