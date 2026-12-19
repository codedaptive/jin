use super::StoreCall;

impl StoreCall {
    pub(crate) fn results_unreadable(&self, test: &str, ids: &[String]) {
        (self.say)(&match ids {
            [id] => format!(
                "the result {id} of {test} is one Jin cannot read or use (its output cannot be read): it goes when forget clears its key, and stays otherwise."
            ),
            _ => format!(
                "the results {} of {test} are ones Jin cannot read or use (their output cannot be read): they go when forget clears their key, and stay otherwise.",
                ids.join(", ")
            ),
        });
    }
}

#[cfg(test)]
#[path = "results_unreadable_tests.rs"]
mod tests;
