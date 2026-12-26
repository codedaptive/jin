use std::collections::BTreeSet;

pub(crate) struct AttemptState<'a> {
    pub proved: &'a mut crate::Proved,
    pub unlistable: &'a mut bool,
    pub left_out_names: &'a mut BTreeSet<String>,
    pub paths: &'a crate::left_out_paths::LeftOutPaths,
    pub until: std::time::Instant,
    pub listed: BTreeSet<String>,
    pub refused: BTreeSet<String>,
    pub told: Option<(cjin_runner::StopKind, String)>,
    pub placement_causes: Vec<String>,
    pub unlisted: &'a mut Vec<String>,
    pub call_scope: Option<Vec<String>>,
    pub bound_cut: &'a std::cell::Cell<bool>,
}
