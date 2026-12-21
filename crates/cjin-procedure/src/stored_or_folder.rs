use crate::stored_owners::stored_owners;
use cjin_store::Store;
use std::collections::BTreeMap;

pub(crate) fn stored_or_folder(store: &(dyn Store + Sync), mut owners: BTreeMap<String, String>)
    -> Result<BTreeMap<String, String>, String> {
    let folders: Vec<_> = owners.iter().filter(|(_, file)| file.ends_with('/')).map(|(test, _)| test.clone()).collect();
    owners.extend(stored_owners(store, &folders)?);
    Ok(owners)
}
