use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) fn pending_stale(status: &Value, late: &[&str]) -> Option<NotReady> {
    let counts = ["added", "modified", "removed"].map(|key| status["pendingChanges"][key].as_u64());
    match counts {
        [Some(a), Some(m), Some(r)] if [a, m, r] != [0, 0, 0] && !late.contains(&"pendingChanges") => {
            Some(NotReady::Stale(format!("pending changes: {a} added, {m} modified, {r} removed")))
        }
        _ => None,
    }
}
