use super::State;
use std::collections::BTreeSet;

impl State {
    pub(super) fn delete_receipts(&mut self, ids: &BTreeSet<String>) -> u64 {
        if ids.is_empty() {
            return 0;
        }
        let mut count = 0;
        self.receipts.retain(|(id, _)| {
            let discard = ids.contains(id);
            count += u64::from(discard);
            !discard
        });
        for id in ids {
            self.receipt_envs.remove(id);
            self.receipt_configs.remove(id);
            self.doomed.remove(id);
        }
        count
    }
}
