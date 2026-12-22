use cjin_ting::{NotReady, NotYetWhy::{Building, Queued}};
use serde_json::Value;

pub(crate) fn status_keys(status: &Value) -> Option<NotReady> {
    let layer = &status["layerBuild"];
    if layer.is_null() || layer["state"] == "built" {
        return index_work(status);
    }
    match layer["state"].as_str() {
        Some("queued") => Some(queued(layer)),
        Some("partial") => index_work(status).or_else(|| {
            if status["rebuildInProgress"] == true || status["index"]["state"] == "indexing" {
                return Some(NotReady::NotYet(Building));
            }
            Some(NotReady::Incomplete(layer_text(layer, "layer build partial")))
        }),
        Some("failed") => Some(NotReady::Failed(layer_text(layer, "layer build failed"))),
        _ => Some(NotReady::NotYet(Building)),
    }
}

fn layer_text(layer: &Value, head: &str) -> String {
    match layer["message"].as_str() {
        Some(text) => format!("{head}: {text}"),
        None => head.into(),
    }
}

fn index_work(status: &Value) -> Option<NotReady> {
    let sync = &status["indexSync"];
    match sync["state"].as_str() {
        Some("queued") => Some(queued(sync)),
        Some("running") => Some(NotReady::NotYet(Building)),
        _ if status["indexJob"] == "rebuildingOrRemoving" => Some(NotReady::NotYet(Building)),
        _ => None,
    }
}

fn queued(job: &Value) -> NotReady {
    NotReady::NotYet(job["queuePlace"].as_u64().map_or(Building, Queued))
}
