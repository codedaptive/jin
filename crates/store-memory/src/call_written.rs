use super::{hold_times, CallState, Held, State, KEPT_CALLS};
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
    pub(super) fn call_written(&mut self, tag: &mut CallState, added: Held, now: SystemTime) {
        let held = match tag {
            CallState::Untagged | CallState::AgedOut(..) => return,
            CallState::Tagged(start) => {
                let written = hold_times(now).0;
                self.call_id += 1;
                let order = (start.started_ms, start.pid, self.call_id);
                if cjin_store::known_commit(start.commit.as_deref()).is_none() {
                    start.commit = None;
                }
                self.calls.insert(order, (start.clone(), written.clone()));
                if self.calls.len() > KEPT_CALLS {
                    self.calls.pop_first();
                }
                *tag = CallState::Open(start.clone(), self.call_id);
                &mut self.call_holds.entry(self.call_id).or_insert((written, Held::default())).1
            }
            CallState::Open(start, id) => {
                let (written, cutoff) = hold_times(now);
                let Some((last, held)) = self.call_holds.get_mut(id).filter(|(last, _)| *last >= cutoff) else {
                    self.call_holds.remove(id);
                    *tag = CallState::AgedOut(start.clone(), *id);
                    return;
                };
                if let Some((_, last_write)) = self.calls.get_mut(&(start.started_ms, start.pid, *id)) {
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
