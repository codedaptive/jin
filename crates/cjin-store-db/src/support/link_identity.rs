use super::owner_words::owner_words;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, unread_stored, Unmet, MISSING};
use ccsrv_db::persistence_kit::StorageRow;
use ccsrv_db::DbError;

type Identity = (Option<String>, Option<String>, Option<String>, Option<String>, Vec<Unmet>);

pub(super) fn link_identity(row: &StorageRow) -> Result<Identity, DbError> {
    let cells = ["scope", "owner", "key", "digest"].map(|c| row.text_in(c, c).map(str::to_owned));
    let damage: Vec<&str> = cells.iter().filter_map(|cell| cell.as_ref().err()).map(String::as_str).collect();
    let reason = damage.join("; ");
    let [mut scope, owner, key, digest] = cells.map(Result::ok);
    let digest = digest.filter(|_| scope.is_some() && owner.is_some() && key.is_some());
    if reason.is_empty() {
        return Ok((scope, owner, key, digest, Vec::new()));
    }
    if owner.is_some() && scope.is_none() {
        scope = Some("test".into());
    }
    let identity = ["scope", "owner", "key"].map(|c| row.get(c).cloned()).into();
    let unread = match (&scope, &owner) {
        (Some(scope), Some(owner)) => unread_input("input_links", identity, &owner_words(scope, owner), &reason),
        _ => unread_stored("input_links", identity, "the store's input links", MISSING, &reason),
    };
    Ok((scope, owner, key, digest, vec![unread]))
}

#[cfg(test)]
#[path = "link_identity_tests.rs"]
mod tests;
