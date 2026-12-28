use crate::MetFault;
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Debug, Default)]
pub struct BoundFaults(pub(crate) Mutex<BTreeMap<String, Vec<(u64, MetFault)>>>);

mod attach_listing;
mod attach_run;
mod drain;
mod drain_together;
mod keep;
mod move_to;
mod pass;
mod record;
mod take;

#[cfg(test)]
#[path = "bound_faults_tests.rs"]
mod tests;
