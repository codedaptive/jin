use crate::{not_read_in_time::not_read_in_time, required_fields::required_fields, status_gap::StatusGap, unknown_form::unknown_form};
use cjin_ting::{NotReady, NotYetWhy::{Building, Queued}};
use serde_json::Value;

pub(crate) fn status_keys(status: &Value, stdout: &str) -> Option<(NotReady, StatusGap)> {
    let layer = &status["layerBuild"];
    if [layer, &status["indexSync"]].iter().any(|job| !job["queuePlace"].is_null() && job["queuePlace"].as_u64().is_none()) {
        return Some((unknown_form(stdout), StatusGap::Unread));
    }
    if layer.is_null() || layer["state"] == "built" {
        return index_work(status);
    }
    Some(match layer["state"].as_str() {
        Some("queued") => queued(layer),
        Some("running") => (NotReady::NotYet(Building), StatusGap::Read),
        Some("partial") => index_work(status).unwrap_or_else(|| (partial(status, layer), StatusGap::Read)),
        Some("failed") => (NotReady::Failed(layer_text(layer, "layer build failed")), StatusGap::Read),
        Some(_) => (NotReady::NotYet(Building), StatusGap::UnknownState),
        None => state_not_text(status, layer, stdout),
    })
}

fn state_not_text(status: &Value, layer: &Value, stdout: &str) -> (NotReady, StatusGap) {
    if !layer.is_object() || !layer["state"].is_null() {
        return (unknown_form(stdout), StatusGap::Unread);
    }
    let Some(late) = not_read_in_time(status, &["layerBuild", "layerBuild.state"]) else {
        return (unknown_form(stdout), StatusGap::Unread);
    };
    let gap = if late.is_empty() { StatusGap::Unread } else { StatusGap::Late };
    match required_fields("status", &[("layerBuild.state", late.is_empty())], &late) {
        Err(answer) => (answer, gap),
        Ok(()) => (unknown_form(stdout), StatusGap::Unread),
    }
}

fn partial(status: &Value, layer: &Value) -> NotReady {
    if status["rebuildInProgress"] == true || status["index"]["state"] == "indexing" {
        return NotReady::NotYet(Building);
    }
    NotReady::Incomplete(layer_text(layer, "layer build partial"))
}

fn layer_text(layer: &Value, head: &str) -> String {
    match layer["message"].as_str() {
        Some(text) => format!("{head}: {text}"),
        None => head.into(),
    }
}

fn index_work(status: &Value) -> Option<(NotReady, StatusGap)> {
    let sync = &status["indexSync"];
    match sync["state"].as_str() {
        Some("queued") => Some(queued(sync)),
        Some("running") => Some((NotReady::NotYet(Building), StatusGap::Read)),
        _ if status["indexJob"] == "rebuildingOrRemoving" => Some((NotReady::NotYet(Building), StatusGap::Read)),
        _ => None,
    }
}

fn queued(job: &Value) -> (NotReady, StatusGap) {
    (NotReady::NotYet(job["queuePlace"].as_u64().map_or(Building, Queued)), StatusGap::Read)
}
