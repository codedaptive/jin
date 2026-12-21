use crate::output_of::output_of;
use crate::predicates::{eq, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::{cut_output, output_cut, StoredResult, SKIPPED};
use std::borrow::Cow;
use std::collections::BTreeSet;

pub(super) fn settle_outputs(
    store: &dyn RowStore, results: &[StoredResult], removed: &BTreeSet<String>,
) -> Result<(), DbError> {
    for result in results.iter().filter(|r| !removed.contains(&r.id)) {
        let Ok(Some(text)) = output_of(store, &result.id)? else { continue };
        if result.outcome == "error" && cjin_rows::skip("error", || Ok::<_, DbError>([&text]))? {
            let which = eq("observations", "id", &result.id);
            store.update("observations", values(&[("outcome", SKIPPED)], &[]), &which).map_err(Db::kit)?;
        }
        if output_cut(&text).is_some() {
            continue;
        }
        if let Cow::Owned(cut) = cut_output(&text) {
            let which = eq("outputs", "id", &result.id);
            store.update("outputs", values(&[("text", &cut)], &[]), &which).map_err(Db::kit)?;
        }
    }
    Ok(())
}
