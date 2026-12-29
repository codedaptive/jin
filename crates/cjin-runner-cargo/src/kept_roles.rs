use super::Cargo;
use cjin_cases::{FileRoles, RunnerConfig};

impl Cargo<'_> {
    pub(super) fn kept_roles(&self, runner: &RunnerConfig, tests: &[String]) -> FileRoles {
        use cjin_cases::{FileRole, TestCase, TestKind};

        let mut roles = FileRoles::default();
        for case in tests.iter().filter_map(|id| TestCase::parse(id, runner)) {
            let TestKind::Cargo { kind, .. } = &case.kind else { continue };
            if kind == "doc" {
                if let Ok(Some(file)) = self.stored_file(&case) {
                    roles.place(&file, FileRole::ProductWithTests);
                }
                continue;
            }
            let Some(file) = self.placed.lock().unwrap_or_else(|e| e.into_inner()).get(&case.id).cloned() else { continue };
            let folder = file.ends_with('/');
            if folder && matches!(kind.as_str(), "unit" | "lib" | "bin") { continue; }
            if folder || kind == "test" || self.is_test_module(&file) {
                roles.place(&file, FileRole::TestFile);
            } else {
                roles.place(&file, FileRole::ProductWithTests);
            }
        }
        roles
    }
}

#[cfg(test)]
#[path = "kept_roles_tests.rs"]
mod tests;
