use crate::behind_names::behind_names;
use crate::{build_note::build_note, catch_up_error::CatchUpError, not_read_in_time::not_read_in_time, preview::preview, CliTing};
use cjin_ting::{NotReady, TingError};
use std::time::Instant;

type PendingState = (CatchUpError, Option<Vec<String>>);

pub(crate) fn checkpoint(ting: &CliTing, window: Option<Instant>, lasts: u64) -> Result<Option<PendingState>, TingError> {
    let top = ting.top.to_string_lossy();
    let (status, stdout, stderr) = ting.call(&["checkpoint", "--json", &top], None, window)?;
    if let Some(why) = build_note(&stdout, &ting.top, "checkpoint")? {
        return Ok(Some((CatchUpError::Unchanged(TingError::NotYet { folder: ting.top.clone(), why }), None)));
    }
    if stderr.contains("Ting not initialized in ") {
        return Err(TingError::NoIndex(ting.top.clone()));
    }
    if status.code() == Some(2) {
        return Ok(None);
    }
    let value: serde_json::Value = serde_json::from_str(&stdout)
        .map_err(|_| checkpoint_fault(status, &stdout, &stderr))?;
    let late = not_read_in_time(&value, &[("fresh", "fresh"), ("pending", "pending")]).ok_or_else(|| {
        TingError::NotReady(NotReady::Incomplete(format!(
            "ccting checkpoint gave a state Jin does not know: {}", preview(&stdout)
        )))
    })?;
    if !late.is_empty() {
        return Err(TingError::NotReady(NotReady::Incomplete(format!(
            "ccting checkpoint did not read in time: {}", late.join(", ")
        ))));
    }
    let fresh = value.get("fresh").and_then(|v| v.as_bool()).unwrap_or(status.success());
    let pending = value.get("pending").and_then(|v| v.as_u64()).unwrap_or(0);
    if fresh && pending == 0 {
        return Ok(None);
    }
    let state = CatchUpError::Behind(format!(
        "{}; still behind after asking Ting to catch up (ccting sync) for up to {lasts} s",
        reasons(&value, pending)
    ));
    Ok(Some((state, behind_names(&value, pending))))
}

fn checkpoint_fault(status: std::process::ExitStatus, stdout: &str, stderr: &str) -> TingError {
    if !status.success() {
        return TingError::Other(format!("{status}: {}", stderr.trim()));
    }
    TingError::NotReady(NotReady::PlainText(preview(stdout).into()))
}

fn reasons(value: &serde_json::Value, pending: u64) -> String {
    let mut reasons: Vec<String> = value["completeness"]["reasons"].as_array().into_iter().flatten().filter_map(|r| {
        let kind = r.get("kind")?.as_str()?;
        let detail = r.get("detail").and_then(|d| d.as_str()).unwrap_or_default();
        Some(if detail.is_empty() { kind.to_string() } else { format!("{kind}: {detail}") })
    }).collect();
    if reasons.is_empty() {
        let detail = match pending {
            0 => "Ting's index has not caught up with the working tree".to_string(),
            1 => "1 file pending in Ting's index".to_string(),
            n => format!("{n} files pending in Ting's index"),
        };
        reasons.push(format!("stale: {detail}"));
    }
    reasons.join("; ")
}
