use cjin_ting::{NotReady, NotYetWhy::{Building, Queued}};
use serde_json::Value;

pub(crate) fn status_keys(status: &Value) -> Option<NotReady> {
    let layer = &status["layerBuild"];
    match layer["state"].as_str() {
        Some("queued") => return Some(queued(layer)),
        Some("running" | "waiting") => return Some(NotReady::NotYet(Building)),
        Some("failed") => {
            let detail = layer["error"].as_str().or_else(|| layer["message"].as_str());
            return Some(NotReady::Failed(match detail {
                Some(text) => format!("layer build failed: {text}"),
                None => "layer build failed".into(),
            }));
        }
        _ => {}
    }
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
