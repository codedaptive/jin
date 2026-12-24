mod deadline;
mod found_set_aside;
mod heard;
mod missing;
mod new;
mod newest_missing;
mod opened;
mod or_missing;
mod refusal;
mod refuse;
mod reporting;
mod results_unreadable;
mod saying;
mod set_aside_to_name;
mod unusable;
mod why_unusable;

use cjin_store::{Deadline, SetAside};
use std::sync::atomic::AtomicBool;

pub(crate) struct StoreCall {
    deadline: Deadline,
    refused: std::sync::Mutex<Option<String>>,
    reason: std::sync::Mutex<Option<String>>,
    said: AtomicBool,
    reporting: bool,
    set_aside: std::sync::Mutex<Option<SetAside>>,
    say: Box<dyn Fn(&str) + Send + Sync>,
}
