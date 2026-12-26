use crate::MetFault;
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Debug, Default)]
pub struct BoundFaults(pub(crate) Mutex<BTreeMap<String, Vec<MetFault>>>);
