use super::StoreCall;

impl StoreCall {
    pub(crate) fn refusal(&self) -> Option<String> {
        self.refused.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
