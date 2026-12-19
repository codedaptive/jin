mod deadline;
mod missing;
mod new;
mod or_missing;
mod saying;
mod unusable;

use cjin_store::Deadline;
use std::sync::atomic::AtomicBool;

pub(crate) struct StoreCall {
    deadline: Deadline,
    said: AtomicBool,
    say: Box<dyn Fn(&str) + Send + Sync>,
}
