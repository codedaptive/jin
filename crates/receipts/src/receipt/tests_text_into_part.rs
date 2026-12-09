use super::tests_text::TestsText;
use super::TestsPart;

impl TestsText {
    /// The part, strict both ways: tests that are not counted (`not_counted` true) have none of `passed`, `failed`
    /// and `skipped`, not even as `null`, and read back zeros there; counted tests (no `not_counted`, or false) have
    /// all three as numbers. A `null` flag is refused. Otherwise the message naming the key that disagrees.
    pub(super) fn into_part(self) -> Result<TestsPart, String> {
        let not_counted = match self.not_counted {
            Some(None) => return Err("tests.not_counted is null".to_owned()),
            flag => flag == Some(Some(true)),
        };
        let count = |key: &str, number: Option<Option<u64>>| match (not_counted, number) {
            (true, Some(_)) => Err(format!("tests.{key} is there and tests.not_counted is true")),
            (true, None) => Ok(0),
            (false, None) => Err(format!("tests.{key} is missing and tests are counted")),
            (false, Some(None)) => Err(format!("tests.{key} is null and tests are counted")),
            (false, Some(Some(number))) => Ok(number),
        };
        Ok(TestsPart {
            passed: count("passed", self.passed)?,
            failed: count("failed", self.failed)?,
            skipped: count("skipped", self.skipped)?,
            failures: self.failures,
            list: self.list,
            earlier_list: self.earlier_list,
            missing: self.missing,
        })
    }
}
