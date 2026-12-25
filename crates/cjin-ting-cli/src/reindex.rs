use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) const REINDEX_RECOMMENDED: &str = "reindex recommended";

pub(crate) fn reindex(status: &Value, late: &[&str], unknown: impl FnOnce() -> NotReady) -> Result<(), NotReady> {
    if ["rebuildInProgress", "reindexRecommended", "filesNeedingReindex"].iter().any(|name| late.contains(name)) {
        return Err(unknown());
    }
    let index = &status["index"];
    match (status["rebuildInProgress"].as_bool(), index["reindexRecommended"].as_bool(), index["filesNeedingReindex"].as_u64()) {
        (Some(_), Some(_), Some(n)) if n > 0 => Err(NotReady::Stale(format!("files needing reindexing: {n}"))),
        (Some(_), Some(true), Some(0)) => Err(NotReady::Stale(REINDEX_RECOMMENDED.into())),
        (Some(_), Some(false), Some(0)) => Ok(()),
        _ => Err(unknown()),
    }
}
