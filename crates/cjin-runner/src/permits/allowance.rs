use super::{need_of, Budget, State};
use crate::Guard;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::AtomicUsize;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

pub struct Allowance<'a> {
    pub(crate) budget: &'a dyn Budget,
    pub(crate) guard: &'a dyn Guard,
    pub(crate) state: Mutex<State>,
    pub(crate) count: AtomicUsize,
}

impl<'a> Allowance<'a> {
    pub fn new(budget: &'a dyn Budget, guard: &'a dyn Guard) -> Allowance<'a> {
        Allowance {
            budget,
            guard,
            state: Mutex::new(State {
                shut: None,
                halted: false,
                first: None,
                durations: BTreeMap::new(),
                file_durations: BTreeMap::new(),
                files: BTreeMap::new(),
                head: BTreeSet::new(),
            }),
            count: AtomicUsize::new(0),
        }
    }

    pub(crate) fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn launching(state: &State) -> bool {
        state.shut.is_none() && !state.halted && crate::launch_refused().is_none()
    }

    pub(crate) fn allows(&self, state: &State, cases: &[&TestCase]) -> bool {
        self.budget.fits(need_of(&state.durations, &state.file_durations, &state.files, cases))
            || state.first.is_none()
                && self.budget.fits(Duration::ZERO)
                && !cases.is_empty()
                && cases.iter().all(|case| state.head.contains(&case.id))
    }
}
