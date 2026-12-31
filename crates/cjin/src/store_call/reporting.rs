use super::StoreCall;

impl StoreCall {
    pub(crate) fn reporting() -> StoreCall {
        Self { reporting: true, ..Self::new() }
    }
}
