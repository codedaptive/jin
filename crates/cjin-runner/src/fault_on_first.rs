use crate::{MetFault, TestRun};

pub fn fault_on_first(kept: &mut [Option<TestRun>], fault: &mut Option<MetFault>) {
    if let Some(first) = kept.iter_mut().flatten().next() {
        first.fault = fault.take();
    }
}

#[cfg(test)]
#[path = "fault_on_first_tests.rs"]
mod tests;
