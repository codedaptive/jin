use crate::{observed_answer::observed_answer, stored_result::StoredResult};
use cjin_store::Recorded;

pub(crate) fn passed(
    seen: Option<&[Recorded]>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<bool, String> {
    Ok(matches!(observed_answer(seen, output)?, StoredResult::Answer(answer) if answer.outcome == "pass"))
}
