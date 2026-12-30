use super::MissingStore;
use crate::listing_attempt::ListingAttempt;
use cjin_rows::{written_name, Row, RunEvidence, LIST};
use cjin_runner::{BuildRecords, StopKind};
use std::cell::Cell;
use std::sync::PoisonError;
use std::time::{Instant, SystemTime};

fn unwatched_link(
    store: &MissingStore<'_>, source: &str, scan_stop: &dyn Fn() -> Option<StopKind>,
) -> Result<Option<String>, StopKind> {
    let Some((roots, started)) = store.listing_watch else { return Ok(None) };
    let (Some(watched), Some(root)) = (started.get(), crate::path_of(source)) else { return Ok(None) };
    let cut = Cell::new(None);
    let links = roots.listing_links(root, &|| {
        let stop = cut.get().or_else(scan_stop);
        cut.set(stop);
        stop.is_none()
    });
    if let Some(kind) = cut.get() {
        return Err(kind);
    }
    Ok(links.into_iter().find(|(_, target)| !watched.iter().any(|root| target.starts_with(root))).map(|(link, _)| {
        let path = store.listing_rows.and_then(|rows| link.strip_prefix(rows.top()).ok()).unwrap_or(&link);
        written_name(&path.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/")).to_owned()
    }))
}

impl MissingStore<'_> {
    pub(crate) fn open_listing_draft(
        &self, source: &str, started: (SystemTime, Instant), (ended_monotonic, ended_at): (Instant, SystemTime),
        folders: Vec<Row>, (listed, evidence): (&[Row], RunEvidence), scan_stop: &dyn Fn() -> Option<StopKind>,
        builds: impl FnOnce() -> BuildRecords,
    ) -> Result<(), StopKind> {
        if self.settlement.is_none() {
            return Ok(());
        }
        let builds = builds();
        let unwatched_link = unwatched_link(self, source, scan_stop)?;
        let before: std::collections::HashSet<_> = folders.iter().map(|row| row.name.as_str()).collect();
        let mut reads: Vec<_> = listed.iter().chain(builds.reads.iter().flat_map(|(_, _, rows)| rows))
            .filter(|row| row.kind != LIST || !before.contains(row.name.as_str())).cloned().collect();
        reads.extend(folders);
        let attempt = ListingAttempt { started, ended_at, ended_monotonic, reads, evidence, unwatched_link, builds, inventory: None };
        self.drafts.lock().unwrap_or_else(PoisonError::into_inner).insert(source.to_owned(), attempt);
        Ok(())
    }
}
