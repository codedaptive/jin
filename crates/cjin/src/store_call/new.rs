use super::StoreCall;

impl StoreCall {
    pub(crate) fn new() -> StoreCall {
        Self::saying(|line| eprintln!("cjin: {line}"))
    }
}
