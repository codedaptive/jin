mod deadline;
mod heard;
mod missing;
mod new;
mod newest_missing;
mod or_missing;
mod refusal;
mod refuse;
mod results_unreadable;
mod saying;
mod unusable;
mod why_unusable;

use cjin_store::Deadline;
use std::sync::atomic::AtomicBool;

pub(crate) struct StoreCall {
    deadline: Deadline,
    refused: std::sync::Mutex<Option<String>>,
    reason: std::sync::Mutex<Option<String>>,
    said: AtomicBool,
    say: Box<dyn Fn(&str) + Send + Sync>,
}
