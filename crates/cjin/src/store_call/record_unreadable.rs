use super::StoreCall;

impl StoreCall {
    pub(crate) fn record_unreadable(&self, test: &str, why: &str) {
        self.say_once(format!(
            "{test}: a stored record cannot be read ({why}); nothing forgotten for it, and the next prove runs it."
        ));
    }
}

#[cfg(test)]
#[path = "record_unreadable_tests.rs"]
mod tests;
