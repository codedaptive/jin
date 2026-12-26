use super::Cargo;

impl Cargo<'_> {
    pub(super) fn pass_fault(&self, from: &str, to: &str) -> bool {
        let fault = self.bound_faults.take(from);
        let passed = fault.is_some();
        if let Some(fault) = fault {
            self.bound_faults.record(to, fault);
        }
        passed
    }
}

#[cfg(test)]
#[path = "pass_fault_tests.rs"]
mod tests;
