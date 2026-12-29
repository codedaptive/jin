use crate::path_of::path_of;
use cjin_repo::FileStates;
use cjin_store::{History, Store};

pub const LISTING: &str = "listing";

pub fn remember_listing(store: &(dyn Store + Sync), states: &FileStates, source: &str, why: Option<&str>) -> Result<(), String> {
    let Some(path) = path_of(source) else { return Ok(()) };
    let code = states.code_hash(&[path.to_owned()]);
    if cjin_rows::never_equal(&code) {
        return Ok(());
    }
    let message = format!("{source}\t{code}\t{}", why.unwrap_or_default().replace(['\t', '\n'], " "));
    let missing = cjin_discovery::MissingStore::new(store);
    missing.save_feedback(LISTING, &[source.to_string()], &message)?;
    missing.said().map_or(Ok(()), Err)
}
