use crate::{result::result, End, TestRun};

pub(crate) fn finished(ids: &[String], ended: &std::collections::BTreeMap<String, End>, base: &TestRun) -> Vec<Option<TestRun>> {
    ids.iter().map(|id| ended.get(id).map(|end| result(end, base, 0))).collect()
}
