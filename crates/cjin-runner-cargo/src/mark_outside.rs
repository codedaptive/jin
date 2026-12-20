use super::{program_owner::program_owner, Cargo};
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn mark_outside(&self, case_id: &str, programs: &BTreeSet<String>) {
        let outside = self.outside.lock().unwrap_or_else(|e| e.into_inner());
        let program = programs.iter().find(|p| program_owner(p).is_some_and(|owner| outside.contains(owner)));
        drop(outside);
        if let Some(program) = program {
            self.outputs.lock().unwrap_or_else(|e| e.into_inner()).unknown.insert(case_id.into(), program.clone());
        }
    }
}

#[cfg(test)]
#[path = "mark_outside_tests.rs"]
mod tests;
