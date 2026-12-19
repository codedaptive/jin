use cjin_cases::{TestCase, TestKind};

pub(crate) fn stored_file(case: &TestCase) -> Option<String> {
    matches!(case.kind, TestKind::Pytest { .. }).then(|| case.file()).filter(|file| !file.is_empty())
}
