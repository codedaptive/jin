mod deadline;
mod missing;
mod new;
mod newest_missing;
mod or_missing;
mod record_unreadable;
mod results_unreadable;
mod saying;
mod unusable;

use cjin_store::Deadline;
use std::sync::atomic::AtomicBool;

pub(crate) struct StoreCall {
    deadline: Deadline,
    said: AtomicBool,
    say: Box<dyn Fn(&str) + Send + Sync>,
}
