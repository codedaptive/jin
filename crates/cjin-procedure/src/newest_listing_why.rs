use crate::answering_note::answering_note;
use crate::kept_failure::kept_failure;
use crate::kept_listings::kept_listings;
use crate::ListingWhy;
use cjin_cases::RunnerConfig;
use cjin_repo::{FileStates, Repository};
use cjin_rows::Row;
use cjin_store::Store;
use std::collections::BTreeSet;
use std::path::Path;

pub fn newest_listing_why(
    store: &dyn Store, repo: &dyn Repository, top: &Path, states: &FileStates, runners: &[RunnerConfig], source: &str,
    current: &dyn Fn(&Row) -> String,
) -> Result<Option<ListingWhy>, String> {
    let notes = kept_listings(store)?;
    if let Some(why) = kept_failure(store, &notes, current, runners, source, None, &BTreeSet::new())? {
        return Ok(Some(ListingWhy::Failed(why)));
    }
    answering_note(&notes, repo, top, states, source)
        .map(|answer| answer.map(|_| ListingWhy::Clean))
        .map_err(|fault| fault.message().to_owned())
}
