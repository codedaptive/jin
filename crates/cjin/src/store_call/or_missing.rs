use super::StoreCall;

impl StoreCall {
    pub(crate) fn or_missing<T: Default>(&self, use_store: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        if self.unusable() {
            return Ok(T::default());
        }
        match use_store() {
            Err(e) if self.heard(&e) => self.refusal().map_or(Ok(T::default()), Err),
            result => result,
        }
    }
}

#[cfg(test)]
#[path = "or_missing_tests.rs"]
mod tests;
