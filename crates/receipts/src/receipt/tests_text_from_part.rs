use super::tests_text::TestsText;
use super::TestsPart;

/// The counted text of a part: every count written, no `not_counted`.
impl From<TestsPart> for TestsText {
    fn from(part: TestsPart) -> Self {
        TestsText {
            passed: Some(Some(part.passed)),
            failed: Some(Some(part.failed)),
            skipped: Some(Some(part.skipped)),
            failures: part.failures,
            list: part.list,
            earlier_list: part.earlier_list,
            missing: part.missing,
            not_counted: None,
        }
    }
}
