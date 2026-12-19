use crate::{parse_not_yet::parse_not_yet, preview::preview, too_old::too_old};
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
    if let Some(version) = status["version"].as_str().filter(|v| too_old(v) == Some(true)) {
        return Err(NotReady::TooOld(version.into()));
    }
    readiness(&status, stdout)
}

fn readiness(status: &Value, stdout: &str) -> Result<(), NotReady> {
    let unknown = || NotReady::Incomplete(format!("ccting status gave a state Jin does not know: {}", preview(stdout)));
    let delayed = match status.get("notReadInTime") {
        None => &[][..],
        Some(Value::Array(names)) if names.iter().all(Value::is_string) => names.as_slice(),
        _ => return Err(unknown()),
    };
    if !status.is_object() || !matches!(status["initialized"], Value::Null | Value::Bool(true)) {
        return Err(unknown());
    }
    index_state(status, unknown)?;
    let counts = ["added", "modified", "removed"].map(|key| status["pendingChanges"][key].as_u64());
    if let [Some(a), Some(m), Some(r)] = counts {
        if [a, m, r] != [0, 0, 0] {
            return Err(NotReady::Stale(format!("pending changes: {a} added, {m} modified, {r} removed")));
        }
    }
    required_fields(status, delayed, counts.contains(&None))?;
    match (status["rebuildInProgress"].as_bool(), status["index"]["reindexRecommended"].as_bool()) {
        (Some(_), Some(true)) => Err(NotReady::Stale("reindex recommended".into())),
        (Some(_), Some(false)) => Ok(()),
        _ => Err(unknown()),
    }
}

fn required_fields(status: &Value, delayed: &[Value], pending_missing: bool) -> Result<(), NotReady> {
    let mut late = Vec::new();
    let mut missing = Vec::new();
    for (name, absent) in [
        ("initialized", status["initialized"].is_null()),
        ("version", status["version"].is_null()),
        ("rebuildInProgress", status["rebuildInProgress"].is_null()),
        ("state", status["index"]["state"].is_null()),
        ("pendingChanges", pending_missing),
        ("reindexRecommended", status["index"]["reindexRecommended"].is_null()),
        ("completeness", false),
    ] {
        if delayed.iter().any(|field| field == name) {
            late.push(name);
        } else if absent {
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
