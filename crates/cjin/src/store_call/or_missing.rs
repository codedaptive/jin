use super::StoreCall;
use crate::store_not_ready_nothing_run::store_not_ready_nothing_run;

impl StoreCall {
    pub(crate) fn or_missing<T>(&self, use_store: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        if self.unusable() {
            return Err(store_not_ready_nothing_run(&self.why_unusable().unwrap_or_default()));
        }
        match use_store() {
            Err(e) if self.heard(&e) => Err(self.refusal().unwrap_or_else(|| store_not_ready_nothing_run(&e))),
            result => result,
        }
    }
}

#[cfg(test)]
#[path = "or_missing_tests.rs"]
mod tests;
