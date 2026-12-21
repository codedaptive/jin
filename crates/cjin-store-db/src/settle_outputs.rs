use crate::output_of::output_of;
use crate::predicates::{eq, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::{cut_output, output_cut};
use std::borrow::Cow;

pub(super) fn settle_outputs(store: &dyn RowStore, test: &str) -> Result<(), DbError> {
    let which = eq("observations", "test", test);
    for row in store.query_projected("observations", &["id"], Some(&which), &[], None, None).map_err(Db::kit)? {
        let id = text_of(&row, "id");
        let Ok(Some(text)) = output_of(store, &id)? else { continue };
        if output_cut(&text).is_some() {
            continue;
        }
        if let Cow::Owned(cut) = cut_output(&text) {
            let which = eq("outputs", "id", &id);
            store.update("outputs", values(&[("text", &cut)], &[]), &which).map_err(Db::kit)?;
        }
    }
    Ok(())
}
