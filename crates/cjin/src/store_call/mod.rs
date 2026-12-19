mod deadline;
mod missing;
mod new;
mod newest_missing;
mod or_missing;
mod results_unreadable;
mod saying;
mod unusable;
mod unusable_reason;

use cjin_store::Deadline;
use std::sync::OnceLock;

pub(crate) struct StoreCall {
    deadline: Deadline,
    reason: OnceLock<String>,
    say: Box<dyn Fn(&str) + Send + Sync>,
}
