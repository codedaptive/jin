use crate::{index_of_top::index_of_top, old_version::old_version, parse_not_yet::parse_not_yet, part::part, preview::preview, readiness::readiness, stale_count::stale_count, status_gap::StatusGap, without_stale::without_stale, worktree_mismatch::worktree_mismatch};
use cjin_ting::NotReady;
use serde_json::Value;
use std::path::Path;

pub(crate) fn parse_status(code: Option<i32>, stdout: &str, stderr: &str, top: &Path) -> (Result<(), NotReady>, StatusGap, u64, Vec<String>) {
    let mut gap = StatusGap::Read;
    let status = match status_value(code, stdout, stderr, top, &mut gap) {
        Ok(status) => status,
        Err(answer @ NotReady::NotYet(_)) => {
            let parts = build_parts(stdout);
            return (Err(answer), gap, u64::MAX, parts);
        }
        Err(answer) => return (Err(answer), gap, u64::MAX, vec![]),
    };
    let only_stale = readiness(&without_stale(&status), stdout, &mut StatusGap::Read).is_ok();
    let count = if only_stale { stale_count(&status) } else { u64::MAX };
    match readiness(&status, stdout, &mut gap) {
        Ok(()) => (Ok(()), gap, count, vec![]),
        Err((answer, parts)) => (Err(answer), gap, count, parts),
    }
}

fn build_parts(stdout: &str) -> Vec<String> {
    let Ok(note) = serde_json::from_str::<Value>(stdout) else { return vec![] };
    vec![part("indexBuild", &note["indexBuild"])]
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
