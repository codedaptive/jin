use cjin_store::Store;

pub(crate) fn children_complete(store: &dyn Store, children: &[String]) -> Result<bool, String> {
    for id in children {
        if id.is_empty() || !store.receipt(id).map_err(|e| format!("4:{e}"))?.is_some_and(|r| r.complete) {
            return Ok(false);
        }
    }
    Ok(true)
}
