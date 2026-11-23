//! `Runner`: one runner's answers to the seven duties of spec s10, as function pointers and constant tables.
//!
//! No sibling unit tests: it holds no logic. Each runner's values are proved by the tests of the functions it names
//! and by the run tests that read it through the registry (`Reader::runner`).

use super::named_command::NamedCommand;
use super::read_run::ReadRun;
use super::version_probe::VersionProbe;
use super::versions::Versions;

/// One runner: what a check with `runner = "<name>"` gets for each duty of spec s10. A duty left `None` or empty
/// is one the runner does not have.
pub(crate) struct Runner {
    /// The check's `runner` value that picks this runner.
    pub(crate) name: &'static str,
    /// s10 duty 1: the repository-relative files that pin the toolchain and dependencies, added to every cover.
    pub(crate) pinning_files: &'static [&'static str],
    /// s10 duty 2: the tools that must be installed before the run starts.
    pub(crate) tools: &'static [&'static str],
    /// s10 duty 2: the tool versions the receipt records; `None` records none of the runner's own. The check's
    /// declared tools are recorded whatever it says.
    pub(crate) versions: Option<Versions>,
    /// s10 duty 2: how each tool is asked its version, except a tool with a `tool_form` row, which is asked its row's
    /// way; `None` asks `<tool> --version`.
    pub(crate) version_probe: Option<VersionProbe>,
    /// s10 duties 3, 4, 5 and 7: one entry per test, no test ran, a failed build told from failed tests with its
    /// first errors, and the phrases that mean the run broke. `None`: the runner is not filled, so its checks are
    /// `not available` naming it.
    pub(crate) read_run: Option<ReadRun>,
    /// Whether the run is read from the check's `results` file (moved aside before the run) rather than its output.
    pub(crate) results_file: bool,
    /// s10 duty 6: the command for a named set of tests (`--failed`, `--reach`, `--only`); `None` runs `run` whole,
    /// as does the command's own None, which covers a run that does not start the runner's tool (`make test`,
    /// `env make go test`).
    pub(crate) named_command: Option<NamedCommand>,
}
