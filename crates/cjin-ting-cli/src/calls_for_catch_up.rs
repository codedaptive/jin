use crate::{parse_status::reindex, pending_stale::pending_stale};
use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) fn calls_for_catch_up(status: &Value, late: &[&str]) -> Option<NotReady> {
    pending_stale(status, late).or_else(|| reindex_stale(status, late))
}

fn reindex_stale(status: &Value, late: &[&str]) -> Option<NotReady> {
    if ["rebuildInProgress", "reindexRecommended", "filesNeedingReindex"].iter().any(|name| late.contains(name)) {
        return None;
    }
    reindex(status, || NotReady::NoIndex).err().filter(|answer| matches!(answer, NotReady::Stale(_)))
}
