use crate::{result::result, End, TestRun};

pub(crate) fn finished(ids: &[String], ended: &std::collections::BTreeMap<String, End>, base: &TestRun) -> Vec<Option<TestRun>> {
    let mut runs: Vec<Option<TestRun>> = ids.iter().map(|id| ended.get(id).map(|end| result(end, base))).collect();
    let file_duration_ms = cjin_runner::unowned_ms(base.duration_ms, runs.iter().flatten().map(|run| run.duration_ms));
    for run in runs.iter_mut().flatten() {
        run.file_duration_ms = file_duration_ms;
    }
    runs
}
