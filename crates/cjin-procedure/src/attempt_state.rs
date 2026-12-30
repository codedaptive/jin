use std::collections::BTreeSet;

pub(crate) struct AttemptState<'a> {
    pub proved: &'a mut crate::Proved,
    pub settlement: &'a (dyn cjin_store::RunSettlement + Sync),
    pub watch: Option<(&'a dyn cjin_rows::WatchJudge, std::time::Duration)>,
    pub table: Option<(crate::TableWatch<'a>, &'a std::sync::OnceLock<Vec<std::path::PathBuf>>)>,
    pub work: &'a mut crate::watch_work::WatchWork,
    pub runs_from: u64,
    pub unlistable: &'a mut bool,
    pub left_out_names: &'a mut BTreeSet<String>,
    pub paths: &'a crate::left_out_paths::LeftOutPaths,
    pub until: std::time::Instant,
    pub listed: BTreeSet<String>,
    pub refused: BTreeSet<String>,
    pub told: Option<(cjin_runner::StopKind, String)>,
    pub placement_causes: Vec<String>,
    pub unlisted: &'a mut Vec<String>,
    pub call_scope: Option<Option<Vec<String>>>,
}
