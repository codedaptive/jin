use super::StoreCall;
use cjin_store::Unusable;

impl StoreCall {
    pub(crate) fn heard(&self, line: &str) -> bool {
        if self.refuse(line).is_some() {
            return true;
        }
        if Unusable::of(line).is_some() {
            self.missing(line);
            return true;
        }
        false
    }
}

#[cfg(test)]
#[path = "heard_tests.rs"]
mod tests;
