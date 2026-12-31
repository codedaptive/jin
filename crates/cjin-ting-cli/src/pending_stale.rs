use crate::part::part;
use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) fn pending_stale(status: &Value, late: &[&str]) -> Option<(NotReady, Vec<String>)> {
    if late.contains(&"pendingChanges") {
        return None;
    }
    let pending = &status["pendingChanges"];
    let keys = ["added", "modified", "removed"];
    let [Some(a), Some(m), Some(r)] = keys.map(|key| pending[key].as_u64()) else {
        return None;
    };
    let parts: Vec<_> = keys.into_iter().zip([a, m, r])
        .filter(|(_, count)| *count != 0)
        .map(|(key, _)| part(&format!("pendingChanges.{key}"), &pending[key]))
        .collect();
    (!parts.is_empty()).then(|| (
        NotReady::Stale(format!("pending changes: {a} added, {m} modified, {r} removed")), parts,
    ))
}
