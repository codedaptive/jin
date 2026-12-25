use crate::{not_read_in_time::not_read_in_time, old_version::old_version, parse_not_yet::parse_not_yet, preview::preview, required_fields::required_fields, status_gap::StatusGap, status_keys::status_keys, unknown_form::unknown_form};
use cjin_ting::{NotReady, NotYetWhy};
use serde_json::Value;

pub(crate) const REINDEX_RECOMMENDED: &str = "reindex recommended";

pub(crate) fn parse_status(code: Option<i32>, stdout: &str, stderr: &str) -> (Result<(), NotReady>, StatusGap) {
    let mut gap = StatusGap::Read;
    let answer = status_value(code, stdout, stderr, &mut gap).and_then(|status| readiness(&status, stdout, &mut gap));
    (answer, gap)
}

fn status_value(code: Option<i32>, stdout: &str, stderr: &str, gap: &mut StatusGap) -> Result<Value, NotReady> {
    if let Some(version) = old_version(stdout) {
        return Err(NotReady::TooOld(version));
    }
    if let Some((why, found)) = parse_not_yet(stdout).map_err(NotReady::Failed)? {
        *gap = found;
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
    Ok(status)
}

fn readiness(status: &Value, stdout: &str, gap: &mut StatusGap) -> Result<(), NotReady> {
    let mut unknown = |found| {
        *gap = found;
        unknown_form(stdout)
    };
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
    let late = late_in_known_form(status, &fields.map(|(name, _)| name)).ok_or_else(|| unknown(StatusGap::Unread))?;
    let required = required_fields("status", &fields, &late);
    if fields.iter().any(|(name, absent)| *absent && !late.contains(name)) {
        *gap = StatusGap::Unread;
        return required;
    }
    if let Some((answer, found)) = status_keys(status, stdout) {
        *gap = found;
        return Err(answer);
    }
    let pending = match counts {
        [Some(a), Some(m), Some(r)] if [a, m, r] != [0, 0, 0] && !late.contains(&"pendingChanges") => {
            Some(NotReady::Stale(format!("pending changes: {a} added, {m} modified, {r} removed")))
        }
        _ => None,
    };
    if required.is_err() {
        if let Some(stale) = pending {
            return Err(stale);
        }
        *gap = StatusGap::Late;
        return required;
    }
    index_state(status, &mut unknown)?;
    if let Some(stale) = pending {
        return Err(stale);
    }
    reindex(status, || unknown(StatusGap::Unread))
}

fn late_in_known_form<'a>(status: &Value, read: &[&'a str]) -> Option<Vec<&'a str>> {
    let known = status.is_object()
        && matches!(status["version"], Value::Null | Value::String(_))
        && matches!(status["initialized"], Value::Null | Value::Bool(true));
    if !known {
        return None;
    }
    not_read_in_time(status, read)
}

fn reindex(status: &Value, unknown: impl FnOnce() -> NotReady) -> Result<(), NotReady> {
    let index = &status["index"];
    match (status["rebuildInProgress"].as_bool(), index["reindexRecommended"].as_bool(), index["filesNeedingReindex"].as_u64()) {
        (Some(_), Some(_), Some(n)) if n > 0 => Err(NotReady::Stale(format!("files needing reindexing: {n}"))),
        (Some(_), Some(true), Some(0)) => Err(NotReady::Stale(REINDEX_RECOMMENDED.into())),
        (Some(_), Some(false), Some(0)) => Ok(()),
        _ => Err(unknown()),
    }
}

fn index_state(status: &Value, unknown: impl FnOnce(StatusGap) -> NotReady) -> Result<(), NotReady> {
    let state = &status["index"]["state"];
    let result = match state.as_str() {
        Some("indexing") => Err(NotReady::NotYet(NotYetWhy::Building)),
        Some("partial") => Err(NotReady::Incomplete(reasons(status).unwrap_or_else(|| "index state partial".into()))),
        Some("failed") => Err(NotReady::Failed(reasons(status).unwrap_or_else(|| "index state failed".into()))),
        Some("complete") => Ok(()),
        Some(_) => return Err(unknown(StatusGap::UnknownState)),
        None if state.is_null() => Ok(()),
        None => return Err(unknown(StatusGap::Unread)),
    };
    if status["rebuildInProgress"] == true {
        return Err(NotReady::NotYet(NotYetWhy::Building));
    }
    result?;
    completeness(status)
}

fn completeness(status: &Value) -> Result<(), NotReady> {
    if let Some(value) = status.get("completeness").filter(|value| value["complete"] != true) {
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
