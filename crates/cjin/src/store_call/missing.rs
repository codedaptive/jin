use super::StoreCall;
use cjin_store::Unusable;

impl StoreCall {
    pub(crate) fn missing(&self, why: &str) {
        let reason = Unusable::of(why).map_or_else(|| why.strip_prefix("4:").unwrap_or(why).to_owned(), |e| e.reason);
        if self.reason.set(reason.clone()).is_err() {
            return;
        }
        (self.say)(&format!(
            "Jin cannot use its store for this call ({reason}): {}, and this call saves nothing to it.",
            self.kind.meaning()
        ));
    }
}

#[cfg(test)]
#[path = "missing_tests.rs"]
mod tests;
