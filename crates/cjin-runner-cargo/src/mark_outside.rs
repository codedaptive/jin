use super::Cargo;
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn mark_outside(&self, case_id: &str, programs: &BTreeSet<String>) {
        let mut first = None;
        for program in programs {
            if self.record_outside(program, [case_id]) {
                first.get_or_insert(program);
            }
        }
        if let Some(program) = first {
            self.outputs.lock().unwrap_or_else(|e| e.into_inner()).unknown.insert(case_id.into(), program.clone());
        }
    }
}

#[cfg(test)]
#[path = "mark_outside_tests.rs"]
mod tests;
