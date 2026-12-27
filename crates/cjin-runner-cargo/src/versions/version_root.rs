use crate::{home::Home, Cargo};
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{root_key, StepFault};

impl Cargo<'_> {
    pub(crate) fn version_root(&self, case: &TestCase) -> Option<String> {
        let TestKind::Cargo { root, .. } = &case.kind else { return None };
        Some(version_key(root, &self.home_of(root)))
    }
}

fn version_key(owner: &str, home: &Result<Home, StepFault>) -> String {
    match home {
        Ok(Home::Built { root, .. }) => root_key(root),
        _ => root_key(owner),
    }
}

#[cfg(test)]
#[path = "version_root_tests.rs"]
mod tests;
