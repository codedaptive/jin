use super::Walk;
use crate::calls::unmet::{unread_input, Unmet};
use crate::pruning::exists::exists;
use crate::pruning::live::live;
use crate::support::owner_words::owner_words;
use ccsrv_db::persistence_kit::{RowStore, TypedValue::Text};
use ccsrv_db::DbError;
use cjin_rows::{old_startup_runner, Row, GROUP};

pub(super) fn sweep_groups(
    store: &dyn RowStore, after: &[String], unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    let mut previous = None;
    let mut remove = false;
    Walk::sweep_keys(store, "groups", ["name", "hash", "kind", "member"], after, unread, |fields, unread| {
        let [Some(name), Some(hash), _, _] = fields else { return Ok(true) };
        let key = (name.to_owned(), hash.to_owned());
        if previous.as_ref() == Some(&key) { return Ok(remove); }
        let linked = exists(store, "input_links", &[("scope", "group"), ("owner", name), ("key", hash)])?;
        remove = linked || !live(store, &Row::new(GROUP, name, hash), unread)?;
        if fields.iter().all(Option::is_some) {
            if !linked && remove && old_startup_runner(name).is_some() {
                name_startup(name, hash, unread);
            }
            previous = Some(key);
        }
        Ok(remove)
    })
}

fn name_startup(name: &str, hash: &str, unread: &mut Vec<Unmet>) {
    let owner = owner_words("group", name);
    let identity = ["group", name, hash].map(|value| Some(Text(value.into())));
    unread.push(unread_input("input_links", identity.into(), &owner, "it is stored in a form this Jin cannot read"));
}

#[cfg(test)]
#[path = "sweep_groups_tests.rs"]
mod tests;
