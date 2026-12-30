use crate::Stop;
use std::collections::BTreeSet;

pub struct TraceInputs<'a> {
    pub code: Option<i32>,
    pub stop: Option<Stop>,
    pub ended: Option<cjin_runner::StopKind>,
    pub output: &'a str,
    pub named: &'a std::collections::BTreeMap<String, BTreeSet<std::path::PathBuf>>,
    pub processes: &'a std::collections::BTreeMap<u32, cjin_tracer::Process>,
    pub created: &'a BTreeSet<std::path::PathBuf>,
    pub writes: &'a BTreeSet<std::path::PathBuf>,
    pub reads: &'a mut BTreeSet<std::path::PathBuf>,
    pub failed_reads: &'a mut BTreeSet<std::path::PathBuf>,
    pub kinds: &'a mut std::collections::BTreeMap<std::path::PathBuf, &'static str>,
    pub rows: &'a mut Vec<cjin_rows::Row>,
    pub built: &'a mut Vec<cjin_rows::Row>,
    pub programs: &'a mut std::collections::BTreeMap<std::path::PathBuf, String>,
    pub changed: &'a mut Option<String>,
    pub refusal: &'a mut Option<String>,
    pub inputs_not_known: &'a mut Vec<String>,
    pub shared: &'a mut BTreeSet<std::path::PathBuf>,
}
