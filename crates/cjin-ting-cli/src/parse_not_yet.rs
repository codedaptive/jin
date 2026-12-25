use crate::{is_top::is_top, status_gap::StatusGap};
use cjin_ting::{NotReady, NotYetWhy::{self, Building, Queued}};
use std::path::Path;

pub(crate) fn parse_not_yet(stdout: &str, top: &Path, command: &str) -> Result<Option<(NotYetWhy, StatusGap)>, NotReady> {
    let Ok(answer) = serde_json::from_str::<serde_json::Value>(stdout) else { return Ok(None) };
    let Some(state) = answer.get("indexBuild").filter(|state| !state.is_null()) else { return Ok(None) };
    let place = &answer["queuePlace"];
    let note = match (state.as_str(), place.as_u64()) {
        (Some("building"), _) => (Building, StatusGap::Read),
        (Some("queued"), Some(place)) => (Queued(place), StatusGap::Read),
        (Some("queued"), None) if place.is_null() => (Building, StatusGap::Read),
        (Some("queued"), None) | (None, _) => {
            return Err(NotReady::Failed(format!("ccting answered an index build note Jin cannot read: {}", stdout.trim())));
        }
        (Some(_), _) => (Building, StatusGap::UnknownState),
    };
    match answer["root"].as_str() {
        Some(root) if is_top(root, top) => Ok(Some(note)),
        Some(_) => Err(NotReady::NoIndex),
        None => Err(NotReady::Incomplete(format!("ccting {command} left out: root"))),
    }
}
