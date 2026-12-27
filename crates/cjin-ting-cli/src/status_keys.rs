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
    let in_flight = shown_in_flight(status, late);
    if in_flight.is_some() {
        return in_flight;
    }
    match layer["state"].as_str() {
        None | Some("built") => index_work(status, late),
        Some("partial") => index_work(status, late).or_else(|| late.is_empty().then(|| (partial(status, layer), StatusGap::Read))),
        Some("failed") => Some(calls_for_catch_up(status, late).map_or_else(
            || (NotReady::Failed(layer_text(layer, "layer build failed")), StatusGap::Settled),
            |stale| (stale, StatusGap::Read),
        )),
        Some(_) => Some(unknown_state(status, late)),
    }
}

fn shown_in_flight(status: &Value, late: &[&str]) -> Option<(NotReady, StatusGap)> {
    for job in [&status["layerBuild"], &status["indexSync"]] {
        match job["state"].as_str() {
            Some("queued") => return Some(queued(job)),
            Some("running") => return Some((NotReady::NotYet(Building), StatusGap::Read)),
            _ => {}
        }
    }
    let building = status["indexJob"] == "rebuildingOrRemoving"
        || (status["rebuildInProgress"] == true && !late.contains(&"rebuildInProgress"))
        || (status["index"]["state"] == "indexing" && !late.contains(&"state"));
    building.then_some((NotReady::NotYet(Building), StatusGap::Read))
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
    let Some(late) = not_read_in_time(status, &names.map(|key| (key, key))) else {
        return Some((unknown_form(stdout), StatusGap::Unread));
    };
    let gap = if late.is_empty() { StatusGap::Unread } else { StatusGap::Late };
    required_fields("status", &[(state_name, late.is_empty())], &late).err().map(|answer| (answer, gap))
}

fn partial(status: &Value, layer: &Value) -> NotReady {
    calls_for_catch_up(status, &[]).unwrap_or_else(|| NotReady::Incomplete(layer_text(layer, "layer build partial")))
}

fn layer_text(layer: &Value, head: &str) -> String {
    match layer["message"].as_str() {
        Some(text) => format!("{head}: {text}"),
        None => head.into(),
    }
}

fn index_work(status: &Value, late: &[&str]) -> Option<(NotReady, StatusGap)> {
    status["indexSync"]["state"].as_str().map(|_| unknown_state(status, late))
}

fn unknown_state(status: &Value, late: &[&str]) -> (NotReady, StatusGap) {
    calls_for_catch_up(status, late).map_or((NotReady::NotYet(Building), StatusGap::UnknownState), |stale| (stale, StatusGap::Read))
}

fn queued(job: &Value) -> (NotReady, StatusGap) {
    (NotReady::NotYet(job["queuePlace"].as_u64().map_or(Building, Queued)), StatusGap::Read)
}
