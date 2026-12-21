use super::group_refs::GroupRefs;
use super::prune_step::Walk;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;

pub(super) fn sweep_groups(
    store: &dyn RowStore, after: &[String], refs: &mut Option<GroupRefs>,
) -> Result<Option<Vec<String>>, DbError> {
    let mut previous = None;
    let mut remove = false;
    Walk::sweep_keys(store, "groups", ["name", "hash", "kind", "member"], after, |[name, hash, _, _]| {
        let key = (name.to_owned(), hash.to_owned());
        if previous.as_ref() != Some(&key) {
            let groups = match refs {
                Some(groups) => groups,
                None => refs.insert(GroupRefs::load(store)?),
            };
            remove = !groups.keeps(store, name, hash)?;
            previous = Some(key);
        }
        Ok(remove)
    })
}
