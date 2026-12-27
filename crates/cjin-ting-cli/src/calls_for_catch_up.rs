use crate::{pending_stale::pending_stale, reindex::reindex};
use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) fn calls_for_catch_up(status: &Value, late: &[&str]) -> Option<NotReady> {
    pending_stale(status, late).or_else(|| reindex(status, late, || NotReady::NoIndex).err())
        .map(|(answer, _)| answer)
        .filter(|answer| matches!(answer, NotReady::Stale(_)))
}
