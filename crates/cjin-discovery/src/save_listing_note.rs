use crate::listing::LISTING;
use crate::path_of::path_of;
use cjin_rows::{never_equal, NO_READS};
use cjin_store::{History, Store};

pub fn save_listing_note<E: From<String>>(
    store: &(dyn Store + Sync), code_hash: impl FnOnce(&str) -> Option<String>, source: &str, why: Option<&str>,
    key: Option<&str>, fields: impl FnOnce(Option<&str>) -> Result<Option<(String, String)>, E>,
) -> Result<(), E> {
    let Some(root) = path_of(source) else { return Ok(()) };
    let hash = code_hash(root);
    let code = hash.as_deref().filter(|hash| !never_equal(hash)).unwrap_or(NO_READS);
    let why = why.unwrap_or_default().replace(['\t', '\n'], " ");
    let mut message = format!("{source}\t{code}\t{why}");
    let mut identity = vec![source.to_owned()];
    if why.is_empty() {
        let readable = code != NO_READS;
        match fields(readable.then_some(root))? {
            Some((roles, free)) => message.push_str(&format!("\t{roles}\t{free}")),
            None if key.is_some() => message.push_str("\t\t"),
            None => {}
        }
        if !readable {
            identity.extend([code.into(), "clean".into()]);
        }
    } else if let Some(key) = key {
        identity.extend(["failed".into(), key.into()]);
        message.push_str("\t\t");
    } else {
        identity.push(code.into());
    }
    if let Some(key) = key {
        message.push_str(&format!("\t{key}"));
    }
    let missing = crate::MissingStore::new(store);
    missing.save_feedback(LISTING, &identity, &message)?;
    missing.said().map_or(Ok(()), |error| Err(error.into()))
}
