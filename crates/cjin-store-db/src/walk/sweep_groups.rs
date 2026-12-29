use super::Walk;
use crate::calls::unmet::Unmet;
use crate::pruning::exists::exists;
use crate::pruning::live::live;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use cjin_rows::{Row, GROUP};

pub(super) fn sweep_groups(
    store: &dyn RowStore, after: &[String], unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    let mut previous = None;
    let mut remove = false;
    Walk::sweep_keys(store, "groups", ["name", "hash", "kind", "member"], after, |[name, hash, _, _]| {
        let key = (name.to_owned(), hash.to_owned());
        if previous.as_ref() != Some(&key) {
            remove = exists(store, "input_links", &[("scope", "group"), ("owner", name), ("key", hash)])?
                || !live(store, &Row::new(GROUP, name, hash), unread)?;
            previous = Some(key);
        }
        Ok(remove)
    })
}
