use crate::listing_attempt::ListingAttempt;
use crate::listing_note::listing_note;
use crate::path_of::path_of;
use crate::MissingStore;
use cjin_rows::{never_equal, NO_READS};
use cjin_store::{History, UnsettledListingNote, LISTING_NOTE_KIND};

pub fn save_listing_note<E: From<String>>(
    missing: &MissingStore<'_>, code_hash: impl FnOnce(&str) -> Option<String>, source: &str, why: Option<&str>,
    key: Option<&str>, fields: impl FnOnce(Option<&str>) -> Result<Option<(String, String)>, E>,
) -> Result<(), E> {
    let Some(root) = path_of(source) else { return Ok(()) };
    let draft = missing.take_listing_draft(source);
    if draft.is_none() && missing.settlement.is_some() {
        return missing.said().map_or(Ok(()), |error| Err(error.into()));
    }
    let hash = code_hash(root);
    let code = hash.as_deref().filter(|hash| !never_equal(hash)).unwrap_or(NO_READS);
    let why = why.unwrap_or_default().replace(['\t', '\n'], " ");
    let draft = draft.map(|draft| ListingAttempt { inventory: draft.inventory.filter(|_| code != NO_READS), ..draft });
    let kept = draft.as_ref().is_none_or(|draft| draft.inventory.is_some());
    let roles = if why.is_empty() && kept { fields((code != NO_READS).then_some(root)) } else { Ok(None) };
    let roles = match roles {
        Ok(roles) => roles,
        Err(error) => {
            if let Some(draft) = draft {
                let draft = ListingAttempt { inventory: None, ..draft };
                let _ = stage_note(missing, source, &draft, listing_note(source, NO_READS, &why, None, None));
            }
            return Err(error);
        }
    };
    let (identity, message) = listing_note(source, code, &why, key.filter(|_| kept), roles);
    match draft {
        Some(draft) => stage_note(missing, source, &draft, (identity, message))?,
        None => missing.save_feedback(LISTING_NOTE_KIND, &identity, &message)?,
    }
    missing.said().map_or(Ok(()), |error| Err(error.into()))
}

fn stage_note(
    missing: &MissingStore<'_>, source: &str, draft: &ListingAttempt, (identity, message): (Vec<String>, String),
) -> Result<(), String> {
    let note = UnsettledListingNote { identity: &identity, message: &message };
    missing.save_listing_unsettled(source, draft, note)
}
