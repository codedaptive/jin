//! The pytest runner (spec s10): pytest, and unittest through it. Its place in the seam (`RUNNER`), its pins, its
//! reading of `pytest --version` output, its command for a named set of tests (`failed_command`), which serves s13
//! `--reach` too, given the test files as node ids, the files pytest reads by name (`reach_unplaced`), the `-v` it adds
//! to a run that starts pytest, itself or through a Python launcher, and sets no verbosity (`report_command`; a
//! `pytest` word under any other program, like `make pytest`, is not pytest), and its reading of a run's output: one
//! entry per node id,
//! whether no test ran, the collection errors, the broken phrases and the verdict.
//!
//! Only `-v` names a skipped test by its node id (`<node id> SKIPPED`), so only a `-v` run gives skipped entries,
//! but for an xfail (skipped too), which `-rA` also names by node id: `-rA` names a skipped test as
//! `SKIPPED [1] <file>:<line>: <reason>`, with no node id, and a run without `-v` does not name it. A check written
//! plainly is given `-v`, so it is read from the `-v` lines; a run that sets `-q` is not.
//!
//! The Python launchers read (`is_python_launcher`, each with its reader in `launched_at`): `python`, `uv` and `uvx`,
//! `pipx`, `env`, `poetry`, `pipenv`, `pdm`, `hatch` and `rye`. A run through one of them, in a form its reader reads,
//! is given the `-v` and the narrowing to the failed node ids (`failed_command`) as a plain `pytest` run is.
//!
//! Known gaps. `py` waits for a Windows target: a run through it, like one through any launcher with no reader, is
//! left as written and runs whole, with no added `-v` and no narrowing, so its receipt carries only the test names the
//! run itself prints: the failed and errored node ids of pytest's short summary, and the tests a `-v` or `-rA` in the
//! check's own command names. `hatch run env:pytest` runs whole the same way: its one word names the environment and
//! the command. `poetry`, `pipenv`, `pdm` and `hatch` look a project script of the command's name up first, so
//! a project script named `pytest` runs instead and is given the added words; `rye` does so only where its
//! virtualenv holds no program of that name. The pytest version probe (`pytest_version_probe`) asks through the run's
//! own launcher words, `poetry run pytest --version`, so it can create the environment the launcher would create for
//! the run; a check's `env` that stops the launcher doing so (`POETRY_VIRTUALENVS_CREATE=false`) applies to the probe
//! too. Only a run asks that probe: `tool_versions`, which answers `ccjin status --here` and `ccjin proven --here`,
//! starts no launcher (`probe_starts_launcher`), so there such a check's pytest version is unknown.

mod broken_phrases;
mod collection_errors;
mod failed_command;
mod is_python_launcher;
mod parse_version;
mod pinning_files;
mod probe_starts_launcher;
mod pytest_read;
mod pytest_verdict;
mod pytest_version_probe;
mod pytest_versions;
mod ran_no_tests;
mod reach_unplaced;
mod read_tests;
mod report_command;
mod runner;
mod stats_counts;

#[cfg(test)]
mod broken_phrases_tests;
#[cfg(test)]
mod collection_errors_tests;
#[cfg(test)]
mod failed_command_tests;
#[cfg(test)]
mod parse_version_tests;
#[cfg(test)]
mod pinning_files_tests;
#[cfg(test)]
mod probe_starts_launcher_tests;
#[cfg(test)]
mod pytest_read_tests;
#[cfg(test)]
mod pytest_verdict_tests;
#[cfg(test)]
mod pytest_version_probe_tests;
#[cfg(test)]
mod pytest_versions_tests;
#[cfg(test)]
mod ran_no_tests_tests;
#[cfg(test)]
mod read_tests_tests;
#[cfg(test)]
mod report_command_tests;
#[cfg(test)]
mod recorded_runs;
#[cfg(test)]
mod stats_counts_tests;

pub use broken_phrases::BROKEN_PHRASES;
pub use collection_errors::collection_errors;
pub use failed_command::failed_command;
pub use parse_version::parse_version;
pub use pinning_files::pinning_files;
pub use pytest_verdict::pytest_verdict;
pub use ran_no_tests::ran_no_tests;
pub use read_tests::read_tests;
pub(crate) use report_command::report_command;
pub(crate) use runner::RUNNER;
