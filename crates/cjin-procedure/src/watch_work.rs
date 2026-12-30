use crate::queued_receipt::QueuedReceipt;

#[derive(Default)]
pub(crate) struct WatchWork {
    pub receipts: Vec<QueuedReceipt>,
    pub listings_saved: usize,
    pub told: bool,
}
