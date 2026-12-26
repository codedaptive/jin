use super::predicates::all_eq;
use ccsrv_db::persistence_kit::{RowStore, TypedValue::Text};
use ccsrv_db::{Db, DbError};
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
        let (Some(Text(what)), Some(Text(held))) = (row.get("what"), row.get("id")) else { continue };
        match what.as_str() {
            "result" => own.results.push(held.clone()),
            "receipt" => own.receipts.push(held.clone()),
            "listing" => own.listings.extend(serde_json::from_str::<(String, String)>(held).ok()),
            _ => {}
        }
    }
    Ok(own)
}
