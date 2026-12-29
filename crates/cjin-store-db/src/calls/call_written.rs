use super::call_fresh::call_fresh;
use super::hold_items::hold_items;
use super::hold_row::hold_row;
use crate::support::among_ints::among_ints;
use super::open_call_record::open_call_record;
use crate::support::predicates::{all_eq, values};
use super::release_call::release_call;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::{hold_times, next_call, CallState, CallWrite, Held};
use std::time::SystemTime;

pub(crate) fn call_written(
    store: &dyn RowStore, state: &CallState, held: &Held, wrote: bool, unread: &mut Vec<Unmet>,
) -> Result<CallState, DbError> {
    let (now, cutoff) = hold_times(SystemTime::now());
    let (start, id) = match next_call(state, wrote) {
        CallWrite::Nothing => return Ok(state.clone()),
        CallWrite::Open(start) => (start, open_call_record(store, start, &now)?),
        CallWrite::Renew(start, id) => {
            if !call_fresh(store, id, &cutoff, unread)? {
                release_call(store, &id.to_string())?;
                return Ok(CallState::AgedOut(start.clone(), id));
            }
            store.update("calls", values(&[("last_write", &now)], &[]), &among_ints("calls", "id", &[id])).map_err(Db::kit)?;
            (start, id)
        }
    };
    let name = id.to_string();
    hold_items(store, "call", &name, &held.results, &held.receipts, &held.listings, unread)?;
    store.delete("holds", &all_eq("holds", &[("holder", "call"), ("name", &name), ("what", "written")])).map_err(Db::kit)?;
    hold_row(store, "call", &name, "written", &now, unread)?;
    Ok(CallState::Open(start.clone(), id))
}
