use crate::{observed_answer::observed_answer, stored_result::StoredResult};
use cjin_store::Recorded;

pub(crate) fn passed(
    test: &str,
    seen: Option<&[Recorded]>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<bool, String> {
    Ok(matches!(observed_answer(test, seen, output)?, StoredResult::Answer(answer) if answer.outcome == "pass"))
}
