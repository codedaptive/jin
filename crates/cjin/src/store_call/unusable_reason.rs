use super::StoreCall;

impl StoreCall {
    pub(crate) fn unusable_reason(&self) -> Option<&str> {
        self.reason.get().map(String::as_str)
    }
}
