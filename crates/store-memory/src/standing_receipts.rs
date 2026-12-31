use super::State;
use cjin_store::Receipt;

impl State {
    pub(crate) fn standing_receipts(&self) -> impl DoubleEndedIterator<Item = &(String, Receipt)> {
        self.receipts.iter().filter(|(id, _)| !self.doomed.contains(id))
    }
}
