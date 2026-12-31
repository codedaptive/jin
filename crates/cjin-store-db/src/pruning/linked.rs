use crate::support::among::among;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(crate) fn linked(store: &dyn RowStore, digests: &[&str]) -> Result<bool, DbError> {
    let which = among("input_links", "digest", digests);
    Ok(!store.query("input_links", Some(&which), &[], Some(1), None).map_err(Db::kit)?.is_empty())
}
