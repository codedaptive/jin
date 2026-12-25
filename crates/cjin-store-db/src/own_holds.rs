use super::predicates::all_eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::{known_commit, CallStart, Holder};

pub(super) fn own_holds(store: &dyn RowStore, start: &CallStart, id: i64) -> Result<Holder, DbError> {
    let mut own = Holder {
        folder: start.folder.clone(),
        commit: known_commit(start.commit.as_deref()).map(str::to_owned),
        results: vec![],
        receipts: vec![],
        listings: vec![],
    };
    let which = all_eq("holds", &[("holder", "call"), ("name", &id.to_string())]);
    for row in store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)? {
        let held = text_of(&row, "id");
        match text_of(&row, "what").as_str() {
            "result" => own.results.push(held),
            "receipt" => own.receipts.push(held),
            "listing" => own.listings.push(serde_json::from_str(&held).map_err(|e| DbError::Backend(e.to_string()))?),
            _ => {}
        }
    }
    Ok(own)
}
