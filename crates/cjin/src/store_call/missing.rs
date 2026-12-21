use super::StoreCall;
use cjin_store::Unusable;

impl StoreCall {
    pub(crate) fn missing(&self, why: &str) {
        let unusable = Unusable::of(why);
        let reason = unusable.as_ref().map_or_else(|| why.strip_prefix("4:").unwrap_or(why), |e| e.reason.as_str());
        if self.reason.set(reason.to_owned()).is_err() {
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
