mod call_kind;
mod deadline;
mod meaning;
#[cfg(test)]
mod meaning_tests;
mod missing;
mod new;
mod newest_missing;
mod no_store;
mod or_missing;
mod results_unreadable;
mod saying;
mod store_absent;
mod unusable;
mod unusable_reason;
#[cfg(test)]
mod with_deadline;

pub(crate) use call_kind::CallKind;
use cjin_store::Deadline;
use std::sync::{atomic::AtomicBool, OnceLock};

pub(crate) struct StoreCall {
    deadline: Deadline,
    kind: CallKind,
    reason: OnceLock<String>,
    no_store: AtomicBool,
    say: Box<dyn Fn(&str) + Send + Sync>,
}
