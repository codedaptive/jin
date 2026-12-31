use cjin_cases::{FileRoles, RunnerConfig};
use std::collections::BTreeMap;

pub fn test_file_roles(
    runner: &RunnerConfig, tests: &[String], holders: &BTreeMap<String, Vec<String>>,
) -> FileRoles {
    use cjin_cases::{FileRole, TestCase};

    let mut roles = FileRoles::default();
    for case in tests.iter().filter_map(|id| TestCase::parse(id, runner)) {
        let file = case.file();
        let placed = match holders.get(&case.id).map(Vec::as_slice) {
            Some([holder]) if file.ends_with('/') => holder,
            _ => &file,
        };
        roles.place(placed, FileRole::TestFile);
    }
    roles
}

#[cfg(test)]
#[path = "test_file_roles_tests.rs"]
mod tests;
