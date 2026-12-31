use super::owner_rank::owner_rank;
use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::StorageRow;

pub(crate) fn ranked_owner(link: &StorageRow) -> Option<(bool, &str, &str)> {
    let [Ok(scope), Ok(owner), Ok(key)] = ["scope", "owner", "key"].map(|column| link.text_in(column, column)) else {
        return None;
    };
    if [scope, owner, key].contains(&"") { return None; }
    Some(owner_rank(scope, owner))
}
