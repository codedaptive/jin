use super::{child_rel::child_rel, list_state::list_state, Evaluator};

impl Evaluator {
    pub(super) fn names_now(&self, rel: &str) -> String {
        list_state(&self.top.join(rel), |name, folder| {
            self.passes_over(&child_rel(rel, name), folder)
        })
    }
}
