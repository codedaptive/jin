use crate::step::Step;

pub(crate) fn not_kept(level: &str, id: &str, reason: &str) -> Step {
    Step::Blocked(format!("{level} has no receipt in {id}: {}{reason}", cjin_cases::STORE_NOT_READY_NOT_KEPT))
}

#[cfg(test)]
#[path = "not_kept_tests.rs"]
mod tests;
