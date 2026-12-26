mod deadline;
mod found_set_aside;
mod heard;
mod missing;
mod new;
mod newest_missing;
mod opened;
mod or_missing;
mod record_unreadable;
mod refusal;
mod refuse;
mod reporting;
mod say_once;
mod saying;
mod set_aside_to_name;
mod unusable;
mod why_unusable;

use cjin_store::{Deadline, SetAside};
use std::collections::HashSet;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

pub(crate) struct StoreCall {
    deadline: Deadline,
    refused: std::sync::Mutex<Option<String>>,
    reason: std::sync::Mutex<Option<String>>,
    said: AtomicBool,
    reporting: bool,
    set_aside: std::sync::Mutex<Option<SetAside>>,
    named: Mutex<HashSet<String>>,
    say: Box<dyn Fn(&str) + Send + Sync>,
}
