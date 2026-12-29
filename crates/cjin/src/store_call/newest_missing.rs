use super::{Named, StoreCall};

impl StoreCall {
    pub(crate) fn newest_missing(&self, test: &str, why: &str) {
        self.say_once(
            Named::Newest(test.into(), why.into()),
            format!("the newest result of {test} is one Jin cannot read or use ({why}): its result is missing, and an older result never stands in for it."),
        );
    }
}

#[cfg(test)]
#[path = "newest_missing_tests.rs"]
mod tests;
