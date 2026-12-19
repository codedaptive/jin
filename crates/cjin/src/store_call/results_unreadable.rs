use super::StoreCall;

impl StoreCall {
    pub(crate) fn results_unreadable(&self, test: &str, ids: &[String]) {
        (self.say)(&format!(
            "the results {} of {test} are ones Jin cannot read or use (their output cannot be read): they are missing, and forget leaves them.",
            ids.join(", ")
        ));
    }
}

#[cfg(test)]
#[path = "results_unreadable_tests.rs"]
mod tests;
