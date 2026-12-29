use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use crate::support::input_owners::InputOwners;
use crate::support::members_of::members_of;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::DbError;
use std::collections::BTreeMap;

pub(super) fn name_unread_members(
    store: &dyn RowStore, sets: &[StorageRow], orphans: &BTreeMap<String, String>, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    for set in sets {
        let Ok(digest) = set.text_in("digest", "digest") else { continue };
        let members = set.text_in("members", "members").ok().and_then(|data| members_of(digest, data));
        if members.is_some() || orphans.contains_key(digest) {
            continue;
        }
        let name = InputOwners::for_digest(store, set.get("digest"))?;
        let identity = vec![set.get("digest").cloned()];
        unread.push(unread_input("input_sets", identity, &name, "its members cannot be read"));
    }
    Ok(())
}
