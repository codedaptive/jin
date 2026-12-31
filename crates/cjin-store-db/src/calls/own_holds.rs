use crate::support::predicates::all_eq;
use super::unread_hold::unread_hold;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::{RowStore, TypedValue::Text};
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::{known_commit, CallStart, Holder};

pub(super) fn own_holds(
    store: &dyn RowStore, start: &CallStart, id: i64, unread: &mut Vec<Unmet>,
) -> Result<Holder, DbError> {
    let mut own = Holder {
        folder: start.folder.clone(),
        commit: known_commit(start.commit.as_deref()).map(str::to_owned),
        results: vec![],
        receipts: vec![],
        listings: vec![],
    };
    let which = all_eq("holds", &[("holder", "call"), ("name", &id.to_string())]);
    for row in store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)? {
        let held = match row.get("id") {
            Some(Text(held)) => Some(held),
            _ => None,
        };
        let reason = match (text_of(&row, "what").as_str(), held) {
            ("result", Some(held)) => { own.results.push(held.clone()); continue }
            ("receipt", Some(held)) => { own.receipts.push(held.clone()); continue }
            ("written", Some(_)) => continue,
            ("listing", held) => match held.and_then(|held| serde_json::from_str::<(String, String)>(held).ok()) {
                Some(listing) => { own.listings.push(listing); continue }
                None => "its listing cannot be read",
            },
            ("result" | "receipt", None) => "its id cannot be read",
            ("written", None) => "its time cannot be read",
            _ => "what it holds cannot be read",
        };
        unread.push(unread_hold(&row, reason));
    }
    Ok(own)
}
