use super::call_fresh::call_fresh;
use super::own_holds::own_holds;
use super::release_call::release_call;
use super::remove_call::remove_call;
use super::settle::settle;
use super::Database;
use cjin_store::{hold_times, CallKind, CallState, Holder};
use std::time::SystemTime;

impl Database {
    pub(super) fn close_call_record(&self, holder: Option<&Holder>) -> Result<(), String> {
        let mut state = self.call_state();
        if let CallState::Open(start, id) | CallState::AgedOut(start, id) = &*state {
            self.write_guarded("close_call", Self::marked, |store| {
                if start.kind == CallKind::Prove && call_fresh(store, *id, &hold_times(SystemTime::now()).1)? {
                    let order = (start.started_ms, start.pid, *id);
                    match holder {
                        Some(holder) => settle(store, holder, order)?,
                        None => settle(store, &own_holds(store, start, *id)?, order)?,
                    }
                }
                release_call(store, &id.to_string())?;
                remove_call(store, *id)
            }).map_err(|e| self.failure("close_call", e))?;
        }
        *state = CallState::Untagged;
        Ok(())
    }
}
