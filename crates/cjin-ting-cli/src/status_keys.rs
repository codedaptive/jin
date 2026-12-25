use crate::{calls_for_catch_up::calls_for_catch_up, not_read_in_time::not_read_in_time, required_fields::required_fields, status_gap::StatusGap, unknown_form::unknown_form};
use cjin_ting::{NotReady, NotYetWhy::{Building, Queued}};
use serde_json::Value;

pub(crate) fn status_keys(status: &Value, stdout: &str, late: &[&str]) -> Option<(NotReady, StatusGap)> {
    let layer = &status["layerBuild"];
    if [layer, &status["indexSync"]].iter().any(|job| !job["queuePlace"].is_null() && job["queuePlace"].as_u64().is_none()) {
        return Some((unknown_form(stdout), StatusGap::Unread));
    }
    let without_state = [["layerBuild", "layerBuild.state"], ["indexSync", "indexSync.state"]]
        .into_iter()
        .filter_map(|names| state_not_text(status, names, stdout))
        .min_by_key(|(_, gap)| *gap == StatusGap::Late);
    if without_state.is_some() {
        return without_state;
    }
    match layer["state"].as_str() {
        None | Some("built") => index_work(status, late),
        Some("queued") => Some(queued(layer)),
        Some("running") => Some((NotReady::NotYet(Building), StatusGap::Read)),
        Some("partial") => index_work(status, late).or_else(|| late.is_empty().then(|| (partial(status, layer), StatusGap::Read))),
        Some("failed") => Some(calls_for_catch_up(status, late).map_or_else(
            || (NotReady::Failed(layer_text(layer, "layer build failed")), StatusGap::Settled),
            |stale| (stale, StatusGap::Read),
        )),
        Some(_) => Some((NotReady::NotYet(Building), StatusGap::UnknownState)),
    }
}

fn state_not_text(status: &Value, names: [&str; 2], stdout: &str) -> Option<(NotReady, StatusGap)> {
    let [name, state_name] = names;
    let job = &status[name];
    if job.is_null() || job["state"].is_string() {
        return None;
    }
    if !job.is_object() || !job["state"].is_null() {
        return Some((unknown_form(stdout), StatusGap::Unread));
    }
    let Some(late) = not_read_in_time(status, &names) else {
        return Some((unknown_form(stdout), StatusGap::Unread));
    };
    let gap = if late.is_empty() { StatusGap::Unread } else { StatusGap::Late };
    required_fields("status", &[(state_name, late.is_empty())], &late).err().map(|answer| (answer, gap))
}

fn partial(status: &Value, layer: &Value) -> NotReady {
    if status["rebuildInProgress"] == true || status["index"]["state"] == "indexing" {
        return NotReady::NotYet(Building);
    }
    calls_for_catch_up(status, &[]).unwrap_or_else(|| NotReady::Incomplete(layer_text(layer, "layer build partial")))
}

fn layer_text(layer: &Value, head: &str) -> String {
    match layer["message"].as_str() {
        Some(text) => format!("{head}: {text}"),
        None => head.into(),
    }
}

fn index_work(status: &Value, late: &[&str]) -> Option<(NotReady, StatusGap)> {
    let sync = &status["indexSync"];
    match sync["state"].as_str() {
        Some("queued") => Some(queued(sync)),
        Some("running") => Some((NotReady::NotYet(Building), StatusGap::Read)),
        _ if status["indexJob"] == "rebuildingOrRemoving" => Some((NotReady::NotYet(Building), StatusGap::Read)),
        Some(_) => Some(calls_for_catch_up(status, late).map_or((NotReady::NotYet(Building), StatusGap::UnknownState), |stale| (stale, StatusGap::Read))),
        None => None,
    }
}

fn queued(job: &Value) -> (NotReady, StatusGap) {
    (NotReady::NotYet(job["queuePlace"].as_u64().map_or(Building, Queued)), StatusGap::Read)
}
