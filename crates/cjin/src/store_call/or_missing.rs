use super::StoreCall;
use cjin_store::Unusable;

impl StoreCall {
    pub(crate) fn or_missing<T: Default>(&self, use_store: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        if self.unusable() {
            return Ok(T::default());
        }
        match use_store() {
            Err(e) if Unusable::of(&e).is_some() => {
                self.missing(&e);
                Ok(T::default())
            }
            result => result,
        }
    }
}

#[cfg(test)]
#[path = "or_missing_tests.rs"]
mod tests;
