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
mod refused_at;
mod refused_first;
mod reporting;
mod say_once;
mod saying;
mod set_aside_to_name;
mod unread_findings;
mod unusable;
mod why_unusable;

use cjin_store::{Deadline, SetAside};
use std::collections::HashSet;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use std::time::Instant;

#[derive(PartialEq, Eq, Hash)]
enum Named {
    Newest(String, String),
    Forget(String),
    Result(String),
}

pub(crate) struct StoreCall {
    deadline: Deadline,
    refused: std::sync::Mutex<Option<String>>,
    refused_at: Mutex<Option<Instant>>,
    refused_first: AtomicBool,
    reason: std::sync::Mutex<Option<String>>,
    said: AtomicBool,
    reporting: bool,
    set_aside: std::sync::Mutex<Option<SetAside>>,
    named: Mutex<HashSet<Named>>,
    say: Box<dyn Fn(&str) + Send + Sync>,
}
