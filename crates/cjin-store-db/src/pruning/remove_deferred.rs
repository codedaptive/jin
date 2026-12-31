use crate::reads::delete_receipt::delete_receipt;
use crate::reads::doomed_receipts::doomed_receipts;
use super::live_held::live_held;
use crate::calls::live_holders::LiveHolders;
use crate::walk::Tally;
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;

pub(crate) fn remove_deferred(
    store: &dyn RowStore, holders: &LiveHolders, tally: &mut Tally, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let (deferred, damaged) = doomed_receipts(store)?;
    unread.extend(damaged);
    let ids: Vec<_> = deferred.iter().map(String::as_str).collect();
    let open = live_held(store, "receipt", &ids, &holders.calls_only(), unread)?;
    for id in deferred.difference(&open) {
        delete_receipt(store, id)?;
        tally.receipts += 1;
    }
    Ok(())
}
