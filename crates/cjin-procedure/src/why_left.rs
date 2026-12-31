use crate::builds_from_once::BuildsFromOnce;
use crate::call_stopped::call_stopped;
use crate::cases::Listed;
use crate::listed_reasons::listed_reasons;
use crate::prove::Run;
use crate::selection::Selection;

impl Run<'_> {
    pub(crate) fn why_left(&self, once: &BuildsFromOnce, id: &str, level: &str, listed: &Listed, picked: &Selection) -> Vec<String> {
        left_reasons(
            listed, picked, self.changed_files(id, level), &|folder, file| self.target_contains(once, &listed.case, folder, file),
            &|_, file| call_stopped() && self.target_answer(once, &listed.case, file).is_none(),
        )
    }
}

fn left_reasons(
    listed: &Listed, picked: &Selection, changed: &[String], contains: &dyn Fn(&[String], &str) -> bool,
    unanswered: &dyn Fn(&[String], &str) -> bool,
) -> Vec<String> {
    let why = listed_reasons(listed, picked, changed, true, contains);
    if why.is_empty() { listed_reasons(listed, picked, changed, false, unanswered) } else { why }
}

#[cfg(test)]
#[path = "why_left_tests.rs"]
mod tests;
