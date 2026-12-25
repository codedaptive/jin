use super::settle::clear_unknown_commit::clear_unknown_commit;
use super::{call_order, hold_times, next_call, CallState, CallWrite, Held, State, KEPT_CALLS};
use std::time::SystemTime;

fn merge<T: Ord>(items: &mut Vec<T>, added: Vec<T>) {
    if added.is_empty() {
        return;
    }
    items.extend(added);
    items.sort_unstable();
    items.dedup();
}

impl State {
    pub(super) fn call_written(&mut self, tag: &mut CallState, added: Held, wrote: bool, now: SystemTime) {
        let (written, cutoff) = hold_times(now);
        let held = match next_call(tag, wrote) {
            CallWrite::Nothing => return,
            CallWrite::Open(start) => {
                let mut start = start.clone();
                clear_unknown_commit(&mut start.commit);
                self.call_id += 1;
                self.calls.insert(call_order(&start, self.call_id), (start.clone(), written.clone()));
                if self.calls.len() > KEPT_CALLS {
                    self.calls.pop_first();
                }
                *tag = CallState::Open(start, self.call_id);
                &mut self.call_holds.entry(self.call_id).or_insert((written, Held::default())).1
            }
            CallWrite::Renew(start, id) => {
                let Some((last, held)) = self.call_holds.get_mut(&id).filter(|(last, _)| *last >= cutoff) else {
                    self.call_holds.remove(&id);
                    *tag = CallState::AgedOut(start.clone(), id);
                    return;
                };
                if let Some((_, last_write)) = self.calls.get_mut(&call_order(start, id)) {
                    *last_write = written.clone();
                }
                *last = written;
                held
            }
        };
        merge(&mut held.results, added.results);
        merge(&mut held.receipts, added.receipts);
        merge(&mut held.listings, added.listings);
    }
}

#[cfg(test)]
#[path = "call_written_tests.rs"]
mod tests;
