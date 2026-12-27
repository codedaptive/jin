use crate::{calls_for_catch_up::calls_for_catch_up, not_read_in_time::not_read_in_time, part::part, pending_stale::pending_stale, reindex::reindex, required_fields::required_fields, status_gap::StatusGap, status_keys::status_keys, unknown_form::unknown_form};
use cjin_ting::NotReady;
use serde_json::Value;

type Verdict = (NotReady, Vec<String>);

pub(crate) fn readiness(status: &Value, stdout: &str, gap: &mut StatusGap) -> Result<(), Verdict> {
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
        .ok_or_else(|| {
            *gap = StatusGap::Unread;
            (unknown_form(stdout), vec![])
        })?;
    let fields = fields.map(|(name, _, absent)| (name, absent));
    let required = required_fields("status", &fields, &late);
    if fields.iter().any(|(name, absent)| *absent && !late.contains(name)) {
        *gap = StatusGap::Unread;
        return required.map_err(|answer| (answer, vec![]));
    }
    let (keys, states) = status_keys(status, stdout, &late);
    let keys = match keys {
        Some((answer, StatusGap::Unread)) => {
            *gap = StatusGap::Unread;
            return Err((answer, states));
        }
        keys => keys,
    };
    match first_held(status, stdout, &late, keys, required, gap) {
        Ok(()) => Ok(()),
        Err(answer) if *gap == StatusGap::Unread => Err((answer, vec![])),
        Err(answer) => Err((answer, held(status, &late, states, *gap == StatusGap::Late))),
    }
}

fn first_held(
    status: &Value, stdout: &str, late: &[&str], keys: Option<(NotReady, StatusGap)>,
    required: Result<(), NotReady>, gap: &mut StatusGap,
) -> Result<(), NotReady> {
    if let Some((answer, found)) = keys {
        *gap = found;
        return Err(answer);
    }
    if let Err(answer) = required {
        if let Some(stale) = calls_for_catch_up(status, late) {
            return Err(stale);
        }
        *gap = StatusGap::Late;
        return Err(answer);
    }
    let mut unknown = |found| {
        *gap = found;
        unknown_form(stdout)
    };
    if let Err((answer, _)) = index_state(status, late, &mut unknown) {
        return Err(catch_up_first(status, late, answer, gap));
    }
    if let Some((stale, _)) = pending_stale(status, late) {
        return Err(stale);
    }
    reindex(status, late, || unknown(StatusGap::Unread)).map_err(|(answer, _)| answer)
}

fn held(status: &Value, late: &[&str], mut parts: Vec<String>, late_job: bool) -> Vec<String> {
    let index = if late.contains(&"state") { completeness(status, late) } else { index_state(status, late, |_| NotReady::NoIndex) };
    if let Err((_, states)) = index {
        for state in states {
            if !parts.contains(&state) { parts.push(state); }
        }
    }
    for (_, more) in pending_stale(status, late).into_iter().chain(reindex(status, late, || NotReady::NoIndex).err()) {
        parts.extend(more);
    }
    if late_job || !late.is_empty() {
        parts.push(part("notReadInTime", &status["notReadInTime"]));
    }
    parts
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

fn index_state(status: &Value, late: &[&str], unknown: impl FnOnce(StatusGap) -> NotReady) -> Result<(), Verdict> {
    let state = &status["index"]["state"];
    let answer = match state.as_str() {
        Some("partial") => NotReady::Incomplete(reasons(status).unwrap_or_else(|| "index state partial".into())),
        Some("failed") => NotReady::Failed(reasons(status).unwrap_or_else(|| "index state failed".into())),
        Some("complete") => return completeness(status, late),
        Some(_) => unknown(StatusGap::UnknownState),
        None if state.is_null() => return completeness(status, late),
        None => return Err((unknown(StatusGap::Unread), vec![])),
    };
    Err((answer, vec![part("index.state", state)]))
}

fn completeness(status: &Value, late: &[&str]) -> Result<(), Verdict> {
    if late.contains(&"completeness") {
        return Ok(());
    }
    if let Some(value) = status.get("completeness").filter(|value| value["complete"] != true) {
        return Err((
            NotReady::Incomplete(reasons(status).unwrap_or_else(|| format!("completeness: {value}"))),
            vec![match value.get("complete") {
                Some(complete) => part("completeness.complete", complete),
                None => part("completeness", value),
            }],
        ));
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
