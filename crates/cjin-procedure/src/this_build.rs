use cjin_store::Observation;

pub(crate) fn this_build(result_id: &str, seen: &[&Observation], running: &str) -> bool {
    seen.iter().find(|o| o.id == result_id).is_some_and(|o| cjin_rows::same_build(o.cjin.as_deref(), running))
}

#[cfg(test)]
#[path = "this_build_tests.rs"]
mod tests;
