mod deadline;
mod deadline_passed;
#[cfg(test)]
mod deadline_passed_tests;
#[cfg(test)]
mod with_deadline;
mod missing;
mod new;
mod newest_missing;
mod or_missing;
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
