use crate::{calls_for_catch_up::calls_for_catch_up, index_of_top::index_of_top, not_read_in_time::not_read_in_time, old_version::old_version, parse_not_yet::parse_not_yet, pending_stale::pending_stale, preview::preview, reindex::reindex, required_fields::required_fields, stale_count::stale_count, status_gap::StatusGap, status_keys::status_keys, unknown_form::unknown_form, without_stale::without_stale, worktree_mismatch::worktree_mismatch};
use cjin_ting::NotReady;
use serde_json::Value;
use std::path::Path;

pub(crate) fn parse_status(code: Option<i32>, stdout: &str, stderr: &str, top: &Path) -> (Result<(), NotReady>, StatusGap, u64) {
    let mut gap = StatusGap::Read;
    let status = match status_value(code, stdout, stderr, top, &mut gap) {
        Ok(status) => status,
        Err(answer) => return (Err(answer), gap, u64::MAX),
    };
    let only_stale = readiness(&without_stale(&status), stdout, &mut StatusGap::Read).is_ok();
    let answer = readiness(&status, stdout, &mut gap);
    (answer, gap, if only_stale { stale_count(&status) } else { u64::MAX })
}

fn status_value(code: Option<i32>, stdout: &str, stderr: &str, top: &Path, gap: &mut StatusGap) -> Result<Value, NotReady> {
    if let Some(version) = old_version(stdout) {
        return Err(NotReady::TooOld(version));
    }
    match parse_not_yet(stdout, top, "status") {
        Ok(None) => {}
        Ok(Some((why, found))) => {
            *gap = found;
            return Err(NotReady::NotYet(why));
        }
        Err(answer) => {
            if matches!(answer, NotReady::Incomplete(_)) {
                *gap = StatusGap::Unread;
            }
            return Err(answer);
        }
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
    if let Some((answer, found)) = worktree_mismatch(&status, stdout).or_else(|| index_of_top(&status, top, stdout).err()) {
        *gap = found;
        return Err(answer);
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
        ("initialized", "initialized", status["initialized"].is_null()),
        ("projectPath", "projectPath", status["projectPath"].is_null()),
        ("version", "version", status["version"].is_null()),
        ("rebuildInProgress", "rebuildInProgress", status["rebuildInProgress"].is_null()),
        ("state", "index.state", status["index"]["state"].is_null()),
        ("pendingChanges", "pendingChanges", counts.contains(&None)),
        ("reindexRecommended", "index.reindexRecommended", status["index"]["reindexRecommended"].is_null()),
        ("filesNeedingReindex", "index.filesNeedingReindex", status["index"]["filesNeedingReindex"].is_null()),
        ("completeness", "completeness", false),
    ];
    let late = late_in_known_form(status, &fields.map(|(name, path, _)| (name, path)))
        .ok_or_else(|| unknown(StatusGap::Unread))?;
    let fields = fields.map(|(name, _, absent)| (name, absent));
    let required = required_fields("status", &fields, &late);
    if fields.iter().any(|(name, absent)| *absent && !late.contains(name)) {
        *gap = StatusGap::Unread;
        return required;
    }
    if let Some((answer, found)) = status_keys(status, stdout, &late) {
        *gap = found;
        return Err(answer);
    }
    if required.is_err() {
        if let Some(stale) = calls_for_catch_up(status, &late) {
            return Err(stale);
        }
        *gap = StatusGap::Late;
        return required;
    }
    if let Err(answer) = index_state(status, &mut unknown) {
        return Err(catch_up_first(status, &late, answer, gap));
    }
    if let Some(stale) = pending_stale(status, &late) {
        return Err(stale);
    }
    reindex(status, &late, || unknown(StatusGap::Unread))
}

fn catch_up_first(status: &Value, late: &[&str], answer: NotReady, gap: &mut StatusGap) -> NotReady {
    if !matches!(*gap, StatusGap::Read | StatusGap::UnknownState) {
        return answer;
    }
    if let Some(stale) = calls_for_catch_up(status, late) {
        *gap = StatusGap::Read;
        return stale;
    }
    if *gap == StatusGap::Read && matches!(answer, NotReady::Failed(_)) {
        *gap = StatusGap::Settled;
    }
    answer
}

fn late_in_known_form<'a>(status: &Value, read: &[(&'a str, &str)]) -> Option<Vec<&'a str>> {
    status.as_object()?;
    matches!(status["version"], Value::Null | Value::String(_)).then_some(())?;
    matches!(status["initialized"], Value::Null | Value::Bool(true)).then_some(())?;
    not_read_in_time(status, read)
}

fn index_state(status: &Value, unknown: impl FnOnce(StatusGap) -> NotReady) -> Result<(), NotReady> {
    let state = &status["index"]["state"];
    match state.as_str() {
        Some("partial") => Err(NotReady::Incomplete(reasons(status).unwrap_or_else(|| "index state partial".into()))),
        Some("failed") => Err(NotReady::Failed(reasons(status).unwrap_or_else(|| "index state failed".into()))),
        Some("complete") => completeness(status),
        Some(_) => Err(unknown(StatusGap::UnknownState)),
        None if state.is_null() => completeness(status),
        None => Err(unknown(StatusGap::Unread)),
    }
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
