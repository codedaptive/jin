use super::FaultMet;
use std::sync::Mutex;

pub(crate) struct FaultsMet(pub(super) Mutex<Vec<FaultMet>>);
