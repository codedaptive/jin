use super::{is_late, Raw, Seen, READ};
use serde_json::Value;

pub(crate) fn seen(raw: &Raw) -> Seen {
    if raw.stderr.contains("Ting not initialized in ") {
        return Seen::NoIndex;
    }
    let Ok(v) = serde_json::from_str::<Value>(&raw.stdout) else { return Seen::Unknown };
    if raw.code != Some(0) || !v.is_object() {
        return Seen::Unknown;
    }
    if v["initialized"] == false {
        return Seen::NoIndex;
    }
    if matches!(
        v.get("notReadInTime").filter(|parts| !parts.is_null())
            .map(|parts| parts.as_array().filter(|parts| parts.iter().all(Value::is_string))),
        Some(None)
    ) || !matches!(v["version"], Value::String(_) | Value::Null)
        || !matches!(v["initialized"], Value::Null | Value::Bool(true))
    {
        return Seen::Unknown;
    }
    index_status(&v, v["layerBuild"]["state"].as_str())
}

fn index_status(v: &Value, layer: Option<&str>) -> Seen {
    if left_out(v) || job_form_unread(v) {
        return Seen::Unreadable;
    }
    let state = v["index"]["state"].as_str();
    if !v["index"]["state"].is_null() && state.is_none() {
        return Seen::Unknown;
    }
    if building(v) {
        return Seen::Building;
    }
    if let Some(layer) = layer.filter(|layer| !matches!(*layer, "built" | "partial")) {
        return unsettled_layer(v, layer);
    }
    if v["indexSync"]["state"].is_string() {
        return if catch_up(v) { Seen::Stale } else { Seen::Building };
    }
    if !matches!(state, Some("partial" | "complete")) {
        return Seen::Unknown;
    }
    settled(v, state, layer)
}

fn counts(v: &Value) -> [Option<u64>; 3] {
    ["added", "modified", "removed"].map(|key| v["pendingChanges"][key].as_u64())
}

fn left_out(v: &Value) -> bool {
    [
        ("initialized", v["initialized"].is_null()),
        ("projectPath", v["projectPath"].is_null()),
        ("version", v["version"].is_null()),
        ("rebuildInProgress", v["rebuildInProgress"].is_null()),
        ("state", v["index"]["state"].is_null()),
        ("pendingChanges", counts(v).contains(&None)),
        ("reindexRecommended", v["index"]["reindexRecommended"].is_null()),
        ("filesNeedingReindex", v["index"]["filesNeedingReindex"].is_null()),
    ].iter().any(|(name, absent)| *absent && !is_late(v, name))
}

fn job_form_unread(v: &Value) -> bool {
    let unread = |job: &str| {
        !v[job].is_null() && (v[job]["state"].as_str().is_none()
            || (!v[job]["queuePlace"].is_null() && v[job]["queuePlace"].as_u64().is_none()))
    };
    unread("layerBuild") || unread("indexSync")
}

fn building(v: &Value) -> bool {
    matches!(v["indexSync"]["state"].as_str(), Some("queued" | "running"))
        || v["indexJob"] == "rebuildingOrRemoving"
        || matches!(v["layerBuild"]["state"].as_str(), Some("queued" | "running"))
        || (!is_late(v, "rebuildInProgress") && v["rebuildInProgress"] == true)
        || (!is_late(v, "state") && v["index"]["state"].as_str() == Some("indexing"))
}

fn reindex_formed(v: &Value) -> bool {
    (is_late(v, "rebuildInProgress") || v["rebuildInProgress"].is_boolean())
        && (is_late(v, "reindexRecommended") || v["index"]["reindexRecommended"].is_boolean())
        && (is_late(v, "filesNeedingReindex") || v["index"]["filesNeedingReindex"].is_u64())
}

fn catch_up(v: &Value) -> bool {
    (!is_late(v, "pendingChanges") && counts(v).iter().flatten().any(|n| *n > 0))
        || (reindex_formed(v)
            && ((!is_late(v, "filesNeedingReindex") && v["index"]["filesNeedingReindex"].as_u64().is_some_and(|n| n > 0))
                || (!is_late(v, "reindexRecommended") && v["index"]["reindexRecommended"] == true)))
}

fn unsettled_layer(v: &Value, layer: &str) -> Seen {
    match (catch_up(v), layer) {
        (true, _) => Seen::Stale,
        (false, "failed") => Seen::Failed,
        (false, _) => Seen::Building,
    }
}

fn settled(v: &Value, state: Option<&str>, layer: Option<&str>) -> Seen {
    let (Some(needing), Some(recommended), [Some(added), Some(modified), Some(removed)]) = (
        v["index"]["filesNeedingReindex"].as_u64(),
        v["index"]["reindexRecommended"].as_bool(),
        counts(v),
    ) else {
        return Seen::Unknown;
    };
    if READ.iter().any(|name| is_late(v, name)) || v["rebuildInProgress"].is_null() || v["initialized"].is_null() || !v["version"].is_string() {
        return Seen::Unknown;
    }
    settled_kind(
        added + modified + removed > 0 || needing > 0 || recommended,
        incomplete(v, state, layer),
    )
}

fn incomplete(v: &Value, state: Option<&str>, layer: Option<&str>) -> bool {
    state == Some("partial") || layer == Some("partial")
        || v.get("completeness").is_some_and(|c| c["complete"] != true)
}

fn settled_kind(stale: bool, incomplete: bool) -> Seen {
    match (stale, incomplete) {
        (true, true) => Seen::StaleIncomplete,
        (true, false) => Seen::Stale,
        (false, true) => Seen::IncompleteIdle,
        (false, false) => Seen::Complete,
    }
}
