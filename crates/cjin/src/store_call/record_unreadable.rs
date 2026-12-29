use super::{Named, StoreCall};

impl StoreCall {
    pub(crate) fn record_unreadable(&self, test: &str, why: &str, ids: &[String]) {
        self.named.lock().unwrap_or_else(|e| e.into_inner()).extend(ids.iter().cloned().map(Named::Result));
        self.say_once(
            Named::Forget(test.into()),
            format!("{test}: a stored record cannot be read ({why}); nothing forgotten for it, and the next prove runs it."),
        );
    }
}

#[cfg(test)]
#[path = "record_unreadable_tests.rs"]
mod tests;
