use super::StoreCall;

impl StoreCall {
    pub(crate) fn record_unreadable(&self, test: &str, reason: &str) {
        (self.say)(&format!(
            "{test}: a stored record cannot be read ({reason}); nothing forgotten for it, and the next prove runs it."
        ));
    }
}

#[cfg(test)]
#[path = "record_unreadable_tests.rs"]
mod tests;
