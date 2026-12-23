use super::StoreCall;

impl StoreCall {
    pub(crate) fn why_unusable(&self) -> Option<String> {
        self.reason.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }
}

#[cfg(test)]
#[path = "why_unusable_tests.rs"]
mod tests;
