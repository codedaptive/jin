use crate::{result::result, End, RunError, TestRun};
use cjin_runner::Ending;

pub(crate) fn reported(ids: &[String], ended: &std::collections::BTreeMap<String, End>, base: &TestRun) -> Option<RunError> {
    let kept: Vec<Option<TestRun>> = ids.iter().map(|id| {
        let end = ended.get(id).filter(|end| end.outcome != "pass" && end.outcome != "skipped")?;
        Some(result(end, base, 0))
    }).collect();
    kept.iter().any(Option::is_some).then_some(RunError::from(Ending::Partial).with_kept(kept))
}
