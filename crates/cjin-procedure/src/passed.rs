use crate::{observed_answer::observed_answer, stored_result::StoredResult};
use cjin_store::{Observed, StoredObservation};

pub(crate) fn passed(
    seen: Option<&Observed>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<bool, String> {
    Ok(matches!(observed_answer(seen, output, record)?, StoredResult::Answer(answer) if answer.outcome == "pass"))
}
