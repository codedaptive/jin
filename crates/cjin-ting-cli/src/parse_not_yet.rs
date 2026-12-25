use crate::status_gap::StatusGap;
use cjin_ting::NotYetWhy::{self, Building, Queued};

pub(crate) fn parse_not_yet(stdout: &str) -> Result<Option<(NotYetWhy, StatusGap)>, String> {
    let Ok(answer) = serde_json::from_str::<serde_json::Value>(stdout) else { return Ok(None) };
    let Some(state) = answer.get("indexBuild").filter(|state| !state.is_null()) else { return Ok(None) };
    let place = &answer["queuePlace"];
    match (state.as_str(), place.as_u64()) {
        (Some("building"), _) => Ok(Some((Building, StatusGap::Read))),
        (Some("queued"), Some(place)) => Ok(Some((Queued(place), StatusGap::Read))),
        (Some("queued"), None) if place.is_null() => Ok(Some((Building, StatusGap::Read))),
        (Some("queued"), None) | (None, _) => {
            Err(format!("ccting answered an index build note Jin cannot read: {}", stdout.trim()))
        }
        (Some(_), _) => Ok(Some((Building, StatusGap::UnknownState))),
    }
}
