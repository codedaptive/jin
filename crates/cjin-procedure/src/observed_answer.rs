use crate::answering::answering;
use crate::stored_answer::stored_answer;
use crate::stored_result::StoredResult;
use cjin_store::Recorded;

pub(crate) fn observed_answer(
    observed: Option<&[Recorded]>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<StoredResult, String> {
    let Some(records) = observed else { return Ok(StoredResult::Nothing) };
    let (cut, reads) = answering(records);
    stored_answer(reads, cut, output)
}

#[cfg(test)]
#[path = "observed_answer_tests.rs"]
mod tests;
