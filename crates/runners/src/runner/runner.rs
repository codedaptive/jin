//! `Runner`: one runner's answers to the eight duties of spec s10, to s13 `--reach`, to s7's build time and to s8's
//! learning run, as function pointers and constant tables.
//!
//! No sibling unit tests: it holds no logic. Each runner's values are proved by the tests of the functions it names
//! and by the run tests that read it through the registry (`Reader::runner`).

use super::build_seconds::BuildSeconds;
use super::named_command::NamedCommand;
use super::probe_plan::ProbePlan;
use super::reach_command::ReachCommand;
use super::read_run::ReadRun;
use super::version_probe::VersionProbe;
use super::versions::Versions;
use super::way_finding::WayFinding;

/// A runner's `probe_plan`: the tool, the run's command and a reader of files named relative to the repository root.
type PlanProbe = fn(&str, &procio::Cmd, &dyn Fn(&str) -> Option<String>) -> ProbePlan;

/// One runner: what a check with `runner = "<name>"` gets for each duty of spec s10, for s13 `--reach`, for s7's
/// build time and for s8's learning run. A duty left `None` or empty is one the runner does not have.
pub(crate) struct Runner {
    /// The check's `runner` value that picks this runner.
    pub(crate) name: &'static str,
    /// s10 duty 1: the repository-relative files that pin the toolchain and dependencies, added to every cover.
    pub(crate) pinning_files: &'static [&'static str],
    /// s10 duty 3: the tools that must be installed before the run starts.
    pub(crate) tools: &'static [&'static str],
    /// s10 duty 3: the tool versions the receipt records; `None` records none of the runner's own. The check's
    /// declared tools are recorded whatever it says.
    pub(crate) versions: Option<Versions>,
    /// s10 duty 3: how each tool is asked its version, except a tool with a `tool_form` row, which is asked its row's
    /// way; `None` asks `<tool> --version`. A probe that gives no form for a tool leaves it `(unreadable)`.
    pub(crate) version_probe: Option<VersionProbe>,
    /// s10 duty 3: whether each tool is asked its version for a run of a command (`ProbePlan`), given the tool, the
    /// run's command and a reader that gives the text of a file named relative to the repository root (None when it
    /// is absent or unreadable), so a lock file can say a launcher's pytest is pinned; `None`: every tool is asked.
    pub(crate) probe_plan: Option<PlanProbe>,
    /// s10 duties 4, 5, 6 and 8: one entry per test, no test ran, a failed build told from failed tests with its
    /// first errors, and the phrases that mean the run broke. `None`: the runner is not filled, so its checks are
    /// `not available` naming it.
    pub(crate) read_run: Option<ReadRun>,
    /// s10 duty 8: the runner's phrases that mean the run broke, read by `broken_line`, so a run that printed one
    /// keeps its reader's outcome whatever its exit (`cannot_execute`), and one that hung, passed its limit or was
    /// killed is `broken` with that line (`outcome_verdict`). The shared full-disk lines are `find_broken`'s own, not
    /// listed here.
    pub(crate) broken_phrases: &'static [&'static str],
    /// Whether the run is read from the check's `results` file (moved aside before the run) rather than its output.
    pub(crate) results_file: bool,
    /// s10 duty 7: the command for a named set of tests (`--failed`, `--only`, and the one rerun of a failed run's
    /// failing tests); `None` runs `run` whole and reruns nothing, as does the command's own None, which covers a run
    /// that does not start the runner's tool (`make test`, `env make go test`).
    pub(crate) named_command: Option<NamedCommand>,
    /// s13 `--reach`: the command for a set of test files Tessera named; `None`: the runner cannot run one, so a reach
    /// run runs whole.
    pub(crate) reach_command: Option<ReachCommand>,
    /// s13 `--reach`: the one glob `ts affected --filter` is given for this runner's test files; `None` where
    /// Tessera's own test-file rule already finds them (pytest, go, vitest), where Tessera cannot place the unit
    /// tests (cargo, whose reach run is `--bins --examples`, `--lib` when the package has a library, plus the `--test`
    /// target of each reached `tests/<t>.rs` or `tests/<t>/main.rs`, and runs whole when unsure of the package or the
    /// package holds a doc test), or where there is no reach command (swift, junit).
    pub(crate) reach_filter: Option<&'static str>,
    /// s13 `--reach`: globs of files the runner's tool reads by name, with no import naming them, so Tessera cannot
    /// place a change to one and the reach run runs whole; the pinning files are not repeated here. A glob with no
    /// `/` matches a file name at any depth, one with `/` that path at any depth; `*` stays within a segment, `**`
    /// crosses them.
    pub(crate) reach_unplaced: &'static [&'static str],
    /// s7 and s11's build time, kept apart from test time: the build seconds the run's log shows; `None`: the
    /// runner's output shows no build time it can read, so it is not observed.
    pub(crate) build_seconds: Option<BuildSeconds>,
    /// s8's learning run: the files the runner's tool reads only to find its way, which it does not report; `None`:
    /// the runner names none, so a learning run drops no path on its account.
    pub(crate) way_finding: Option<WayFinding>,
}
