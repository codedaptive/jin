#[path = "edited.rs"]
mod edited;

pub(super) use edited::edited;
use cjin_cases::{ToolFault, NO_TEMP_FOLDER};
use cjin_rows::WatchedChanges;
use cjin_runner::{MetFault, Unkept};
use std::time::Instant;

pub(super) fn lost_event(changes: &WatchedChanges) -> Option<Unkept> {
    changes.lost.then(|| Unkept::Changed("the worktree (a file event was lost)".into()))
}

pub(super) fn mark_failed(changes: &WatchedChanges) -> Option<MetFault> {
    changes.mark_error.clone().map(|cause| MetFault {
        fault: ToolFault::new(NO_TEMP_FOLDER, "The same command once the temporary folder is one Jin can write"),
        cause,
        met: Instant::now(),
    })
}

pub(super) fn parent(name: &str) -> &str {
    name.rsplit_once('/').map_or(".", |(dir, _)| dir)
}
