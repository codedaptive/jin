mod call_kind;
mod deadline;
mod deadline_passed;
#[cfg(test)]
mod deadline_passed_tests;
mod meaning;
#[cfg(test)]
mod meaning_tests;
mod missing;
mod new;
mod newest_missing;
mod or_missing;
mod results_unreadable;
mod saying;
mod unusable;
mod unusable_reason;
#[cfg(test)]
mod with_deadline;

pub(crate) use call_kind::CallKind;
use cjin_store::Deadline;
use std::sync::OnceLock;

pub(crate) struct StoreCall {
    deadline: Deadline,
    kind: CallKind,
    reason: OnceLock<String>,
    say: Box<dyn Fn(&str) + Send + Sync>,
}
