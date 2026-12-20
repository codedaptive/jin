mod deadline;
mod no_store;
mod out_of_time;
#[cfg(test)]
mod out_of_time_tests;
mod store_absent;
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
    absent: AtomicBool,
    timed_out: AtomicBool,
    say: Box<dyn Fn(&str) + Send + Sync>,
}
