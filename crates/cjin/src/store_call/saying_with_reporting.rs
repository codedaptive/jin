use super::StoreCall;

impl StoreCall {
    pub(crate) fn saying_with_reporting(reporting: bool, say: impl Fn(&str) + Send + Sync + 'static) -> StoreCall {
        Self { reporting, ..Self::saying(say) }
    }
}
