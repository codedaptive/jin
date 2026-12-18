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
    let unknown = || NotReady::Failed(format!("unrecognised status: {}", preview(stdout)));
    if status["initialized"] != true {
        return Err(unknown());
    }
    index_state(&status, unknown)?;
    let [Some(a), Some(m), Some(r)] = ["added", "modified", "removed"]
        .map(|key| status["pendingChanges"][key].as_u64()) else {
        return Err(unknown());
    };
    if [a, m, r] != [0, 0, 0] {
        return Err(NotReady::Stale(format!("pending changes: {a} added, {m} modified, {r} removed")));
    }
    if status["index"]["reindexRecommended"] == true {
        return Err(NotReady::Stale("reindex recommended".into()));
    }
    if status["rebuildInProgress"] != false {
        return Err(unknown());
    }
    Ok(())
}

fn index_state(status: &Value, unknown: impl FnOnce() -> NotReady) -> Result<(), NotReady> {
    if status["rebuildInProgress"] == true {
        return Err(NotReady::NotYet(NotYetWhy::Building));
    }
    match status["index"]["state"].as_str() {
        Some("indexing") => return Err(NotReady::NotYet(NotYetWhy::Building)),
        Some("partial") => return Err(NotReady::Incomplete(reasons(status).unwrap_or_else(|| "index state partial".into()))),
        Some("failed") => return Err(NotReady::Failed(reasons(status).unwrap_or_else(|| "index state failed".into()))),
        Some("complete") => {}
        _ => return Err(unknown()),
    }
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
