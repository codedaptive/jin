use cjin_cases::{FileRoles, TestCase};
use cjin_runner::StopKind;
use std::collections::BTreeMap;

#[derive(Default, Debug)]
pub struct Refused {
    pub roles: BTreeMap<String, FileRoles>,
    pub inventory_keys: BTreeMap<String, String>,
    pub failed: Vec<String>,
    pub seen: Vec<String>,
    pub faulted: Vec<(String, String)>,
    pub temp_met: Option<std::time::Instant>,
    pub pending: Vec<(TestCase, Vec<String>)>,
    pub messages: Vec<String>,
    pub whole: Vec<String>,
    pub findings: Vec<String>,
    pub fatal: Option<String>,
    pub fatal_source: Option<String>,
    pub visited: Vec<String>,
    pub stopped: Option<(String, String, StopKind)>,
    pub stopped_at: Option<std::time::Instant>,
    pub tracer_faulted: Vec<String>,
    pub met_faults: Vec<cjin_runner::MetFault>,
    pub went_around: Vec<cjin_runner::MetFault>,
    pub unreadable: Vec<String>,
    pub uncollected: Vec<crate::UncollectedFile>,
    pub unkept: Vec<(String, String, Vec<TestCase>)>,
    pub failed_inventories: Vec<crate::FailedInventory>,
}
