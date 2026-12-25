use crate::{hold_times, CallOrder, CallStart, Held, Holder, State};
use std::time::SystemTime;

impl State {
    pub(super) fn settle_call(
        &mut self, order: CallOrder, start: &CallStart, holder: Option<&Holder>, now: SystemTime,
    ) {
        let (_, cutoff) = hold_times(now);
        let Some((_, held)) = self.call_holds.get_mut(&order.2).filter(|(last, _)| *last >= cutoff) else {
            return;
        };
        if let Some(holder) = holder {
            self.settle(order, holder);
            return;
        }
        let Held { results, receipts, listings } = std::mem::take(held);
        self.settle(order, &Holder {
            folder: start.folder.clone(), commit: cjin_store::known_commit(start.commit.as_deref()).map(str::to_owned),
            results, receipts, listings,
        });
    }
}

#[cfg(test)]
#[path = "settle_call_tests.rs"]
mod tests;
