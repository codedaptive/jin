use crate::{finished::finished, End, RunError, TestRun};
use cjin_runner::Ending;

pub(crate) fn reported(ids: &[String], ended: &std::collections::BTreeMap<String, End>, base: &TestRun) -> Option<RunError> {
    let kept: Vec<Option<TestRun>> = ids.iter().zip(finished(ids, ended, base)).map(|(id, run)| {
        ended.get(id).filter(|end| end.outcome != "pass" && end.outcome != "skipped")?;
        run
    }).collect();
    kept.iter().any(Option::is_some).then_some(RunError::from(Ending::Partial).with_kept(kept))
}
