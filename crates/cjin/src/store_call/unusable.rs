use super::StoreCall;

impl StoreCall {
    pub(crate) fn unusable(&self) -> bool {
        self.reason.get().is_some()
    }
}
