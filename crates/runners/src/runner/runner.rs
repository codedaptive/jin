use super::build_seconds::BuildSeconds;
use super::named_command::NamedCommand;
use super::probe_plan::ProbePlan;
use super::reach_command::ReachCommand;
use super::read_run::ReadRun;
use super::read_times::ReadTimes;
use super::version_probe::VersionProbe;
use super::versions::Versions;
use super::way_finding::WayFinding;

type PlanProbe = fn(&str, &procio::Cmd, &dyn Fn(&str) -> Option<String>) -> ProbePlan;

pub(crate) struct Runner {
    pub(crate) name: &'static str,
    pub(crate) pinning_files: &'static [&'static str],
    pub(crate) tools: &'static [&'static str],
    pub(crate) versions: Option<Versions>,
    pub(crate) version_probe: Option<VersionProbe>,
    pub(crate) probe_plan: Option<PlanProbe>,
    pub(crate) read_run: Option<ReadRun>,
    pub(crate) broken_phrases: &'static [&'static str],
    pub(crate) results_file: bool,
    pub(crate) named_command: Option<NamedCommand>,
    pub(crate) reach_command: Option<ReachCommand>,
    pub(crate) reach_filter: Option<&'static str>,
    pub(crate) reach_unplaced: &'static [&'static str],
    pub(crate) build_seconds: Option<BuildSeconds>,
    pub(crate) way_finding: Option<WayFinding>,
    pub(crate) read_times: Option<ReadTimes>,
}
