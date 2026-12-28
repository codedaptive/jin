#[cfg(test)]
#[path = "root_tests.rs"]
mod tests;

use super::FailedRoots;
use cjin_cases::{TestCase, TestKind};

impl FailedRoots<'_> {
    pub(super) fn root<'c>(&'c self, case: &'c TestCase) -> &'c str {
        self.roots.get(&case.id).map_or(match &case.kind {
            TestKind::Cargo { root, .. } => root,
            _ => &case.runner,
        }, String::as_str)
    }
}
