use crate::{not_read_in_time::not_read_in_time, parse_not_yet::parse_not_yet, preview::preview, too_old::too_old};
use cjin_ting::{NotReady, NotYetWhy};
use serde_json::Value;

pub(crate) fn parse_status(code: Option<i32>, stdout: &str, stderr: &str) -> Result<(), NotReady> {
    if let Some(why) = parse_not_yet(stdout).map_err(NotReady::Failed)? {
        return Err(NotReady::NotYet(why));
    }
    if stderr.contains("Ting not initialized in ") {
        return Err(NotReady::NoIndex);
    }
    if code != Some(0) {
        return Err(NotReady::Failed(match stderr.trim() {
            "" => format!("ccting status exited {} and printed nothing",
                code.map_or_else(|| "by a signal".into(), |n| n.to_string())),
            message => message.into(),
        }));
    }
    let status: Value = serde_json::from_str(stdout).map_err(|_| NotReady::PlainText(preview(stdout).into()))?;
    if status["initialized"] == false {
        return Err(NotReady::NoIndex);
    }
    readiness(&status, stdout)
}

fn readiness(status: &Value, stdout: &str) -> Result<(), NotReady> {
    let unknown = || NotReady::Incomplete(format!("ccting status gave a state Jin does not know: {}", preview(stdout)));
    match &status["version"] {
        Value::String(v) if too_old(v) == Some(true) => return Err(NotReady::TooOld(v.clone())),
        Value::String(_) | Value::Null => {}
        _ => return Err(unknown()),
    }
    let counts = ["added", "modified", "removed"].map(|key| status["pendingChanges"][key].as_u64());
    let fields = [
        ("initialized", status["initialized"].is_null()),
        ("version", status["version"].is_null()),
        ("rebuildInProgress", status["rebuildInProgress"].is_null()),
        ("state", status["index"]["state"].is_null()),
        ("pendingChanges", counts.contains(&None)),
        ("reindexRecommended", status["index"]["reindexRecommended"].is_null()),
        ("filesNeedingReindex", status["index"]["filesNeedingReindex"].is_null()),
        ("completeness", false),
    ];
    let late = not_read_in_time(status, &fields.map(|(name, _)| name)).ok_or_else(unknown)?;
    if !status.is_object() || !matches!(status["initialized"], Value::Null | Value::Bool(true)) {
        return Err(unknown());
    }
    index_state(status, unknown)?;
    if let [Some(a), Some(m), Some(r)] = counts {
        if [a, m, r] != [0, 0, 0] {
            return Err(NotReady::Stale(format!("pending changes: {a} added, {m} modified, {r} removed")));
        }
    }
    required_fields(&fields, &late)?;
    reindex(status, unknown)
}

fn reindex(status: &Value, unknown: impl FnOnce() -> NotReady) -> Result<(), NotReady> {
    let index = &status["index"];
    match (status["rebuildInProgress"].as_bool(), index["reindexRecommended"].as_bool(), index["filesNeedingReindex"].as_u64()) {
        (Some(_), Some(true), _) => Err(NotReady::Stale("reindex recommended".into())),
        (Some(_), Some(false), Some(0)) => Ok(()),
        (Some(_), Some(false), Some(n)) => Err(NotReady::Stale(format!("files needing reindexing: {n}"))),
        _ => Err(unknown()),
    }
}

fn required_fields(fields: &[(&str, bool)], late: &[&str]) -> Result<(), NotReady> {
    let mut missing = Vec::new();
    for &(name, absent) in fields {
        if absent && !late.contains(&name) {
            missing.push(name);
        }
    }
    let mut parts = Vec::new();
    if !late.is_empty() {
        parts.push(format!("did not read in time: {}", late.join(", ")));
    }
    if !missing.is_empty() {
        parts.push(format!("left out: {}", missing.join(", ")));
    }
    if parts.is_empty() {
        return Ok(());
    }
    Err(NotReady::Incomplete(format!("ccting status {}", parts.join("; "))))
}

fn index_state(status: &Value, unknown: impl FnOnce() -> NotReady) -> Result<(), NotReady> {
    let state = &status["index"]["state"];
    let result = match state.as_str() {
        Some("indexing") => Err(NotReady::NotYet(NotYetWhy::Building)),
        Some("partial") => Err(NotReady::Incomplete(reasons(status).unwrap_or_else(|| "index state partial".into()))),
        Some("failed") => Err(NotReady::Failed(reasons(status).unwrap_or_else(|| "index state failed".into()))),
        Some("complete") => Ok(()),
        _ if state.is_null() => Ok(()),
        _ => return Err(unknown()),
    };
    if status["rebuildInProgress"] == true {
        return Err(NotReady::NotYet(NotYetWhy::Building));
    }
    result?;
    if let Some(value) = status.get("completeness") {
        return Err(NotReady::Incomplete(reasons(status).unwrap_or_else(|| format!("completeness: {value}"))));
    }
    Ok(())
}

fn reasons(status: &Value) -> Option<String> {
    let reasons: Vec<_> = status["completeness"]["reasons"].as_array()?.iter().filter_map(|reason| {
        let kind = reason["kind"].as_str()?;
        Some(match reason["detail"].as_str() {
            None | Some("") => kind.to_string(),
            Some(detail) => format!("{kind}: {detail}"),
        })
    }).collect();
    (!reasons.is_empty()).then(|| reasons.join("; "))
}
