use crate::{declined, first_no, Allowance, Ending, GateNo, Permit, RunError};
use cjin_cases::TestCase;
use std::collections::BTreeMap;
use std::sync::atomic::Ordering;
use std::time::Instant;

impl Permit for Allowance<'_> {
    fn open(&self, durations: &BTreeMap<String, i64>, file_durations: &BTreeMap<String, i64>, files: &BTreeMap<String, String>) {
        let mut state = self.state();
        state.durations = durations.clone();
        state.file_durations = file_durations.clone();
        state.files = files.clone();
        state.halted = false;
        state.head.clear();
    }

    fn head(&self, cases: &[&TestCase]) {
        self.state().head = cases.iter().map(|case| case.id.clone()).collect();
    }

    fn checks_passed(&self) -> bool {
        self.guard.passed()
    }

    fn fits(&self, cases: &[&TestCase]) -> bool {
        let state = self.state();
        Self::launching(&state) && self.guard.passed() && self.allows(&state, cases)
    }

    fn start(&self, cases: &[&TestCase]) -> Result<(), RunError> {
        let mut state = self.state();
        let id = cases.first().map_or("", |case| case.id.as_str());
        let passed = self.guard.passed();
        match first_no(state.shut, crate::deadline(), crate::stop_requested_at(), Instant::now()) {
            Some(GateNo::End(stop)) => {
                return Err(RunError::from(Ending::NeverStarted { message: crate::stop_text(stop, id), stop }));
            }
            None if passed && !state.halted => {}
            _ => {
                let reason = if passed { "this call stopped launching" } else { "the store and Ting checks have not passed" };
                return Err(RunError::from(Ending::NotStarted {
                    message: format!("{id} was not started: {reason}; it runs on the next call."),
                }));
            }
        }
        if !self.allows(&state, cases) {
            return Err(declined(cases));
        }
        state.first.get_or_insert_with(Instant::now);
        self.budget.spend();
        Ok(())
    }

    fn first_granted(&self) -> Option<Instant> {
        self.state().first
    }

    fn started(&self) {
        self.count.fetch_add(1, Ordering::SeqCst);
    }

    fn count(&self) -> usize {
        self.count.load(Ordering::SeqCst)
    }

    fn halt(&self) {
        self.state().halted = true;
    }

    fn shut(&self, at: Instant) {
        self.state().shut.get_or_insert(at);
    }

    fn shut_at(&self) -> Option<Instant> {
        self.state().shut
    }
}

#[cfg(test)]
#[path = "permit_for_allowance_tests.rs"]
mod tests;
