use super::call_fresh::call_fresh;
use super::own_holds::own_holds;
use super::release_call::release_call;
use super::remove_call::remove_call;
use super::settle::settle;
use crate::Database;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue};
use cjin_store::{call_order, hold_times, proving, CallState, Holder};
use std::time::SystemTime;

impl Database {
    pub(crate) fn close_call_record(&self, holder: Option<&Holder>) -> Result<(), String> {
        let mut pending = self.9.lock().unwrap_or_else(|e| e.into_inner());
        let mut state = self.call_state();
        if pending.active() {
            *pending = Default::default();
            if let CallState::Open(start, id) = &*state {
                *state = CallState::AgedOut(start.clone(), *id);
            }
        }
        if let CallState::Open(start, id) | CallState::AgedOut(start, id) = &*state {
            let mut unread = vec![];
            let closed = self.write_guarded("close_call", Self::marked, |store| {
                if proving(&state) && call_fresh(store, *id, &hold_times(SystemTime::now()).1, &mut unread)? {
                    let order = call_order(start, *id);
                    match holder {
                        Some(holder) => settle(store, holder, order, &mut unread)?,
                        None => settle(store, &own_holds(store, start, *id, &mut unread)?, order, &mut unread)?,
                    }
                }
                release_call(store, &id.to_string())?;
                remove_call(store, StorageRow::from_pairs([("id", TypedValue::Int(*id))]))
            });
            self.meet(unread);
            closed.map_err(|e| self.failure("close_call", e))?;
        }
        *state = CallState::Untagged;
        Ok(())
    }
}
