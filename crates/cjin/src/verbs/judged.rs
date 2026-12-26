use cjin_store::Observation;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Judged<'a> {
    pub(super) pooled: Vec<&'a Observation>,
    pub(super) held: Vec<String>,
    pub(super) unreadable: BTreeMap<String, String>,
}
