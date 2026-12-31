use crate::part::part;
use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) const REINDEX_RECOMMENDED: &str = "reindex recommended";

pub(crate) fn reindex(status: &Value, late: &[&str], unknown: impl FnOnce() -> NotReady) -> Result<(), (NotReady, Vec<String>)> {
    let index = &status["index"];
    let rebuild = unless_late(late, "rebuildInProgress", status["rebuildInProgress"].as_bool());
    let recommended = unless_late(late, "reindexRecommended", index["reindexRecommended"].as_bool());
    let files = unless_late(late, "filesNeedingReindex", index["filesNeedingReindex"].as_u64());
    if rebuild == Some(None) || recommended == Some(None) || files == Some(None) {
        return Err((unknown(), vec![]));
    }
    let mut parts = Vec::new();
    let reason = match (files.flatten(), recommended.flatten()) {
        (Some(n), _) if n > 0 => {
            parts.push(part("index.filesNeedingReindex", &index["filesNeedingReindex"]));
            format!("files needing reindexing: {n}")
        }
        (_, Some(true)) => REINDEX_RECOMMENDED.into(),
        (Some(_), Some(false)) => return Ok(()),
        _ => return Err((unknown(), vec![])),
    };
    if recommended.flatten() == Some(true) {
        parts.push(part("index.reindexRecommended", &index["reindexRecommended"]));
    }
    Err((NotReady::Stale(reason), parts))
}

fn unless_late<T>(late: &[&str], name: &str, value: Option<T>) -> Option<Option<T>> {
    (!late.contains(&name)).then_some(value)
}
