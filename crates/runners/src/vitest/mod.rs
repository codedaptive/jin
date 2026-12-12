//! The vitest runner (spec s10): its place in the seam (`RUNNER`) and its reading of a vitest run's logged output,
//! from the verbose reporter (one line per test) and the default reporter (its `Failed Tests` and `Failed Suites`
//! sections and its `Tests` summary), as vitest 4 prints them and vitest 5.1.1's verbose reporter prints the same
//! lines, and of `node --version` and `vitest --version` output. The test data under `samples/` is real recorded
//! vitest 4.1.11, 4.1.12 or 5.1.1 output where a recorded log had the case, and written from vitest 4.1.12's reporter
//! source where none did; each test file says which.
//!
//! For s13 `--reach` it gives the command for a set of test files (`reach_command`: the files as positional filters)
//! and the files vitest reads by name (`reach_unplaced`).
//!
//! The runner adds `--reporter=verbose` to a run that starts vitest by name, itself or through a JavaScript launcher
//! (`is_js_launcher`: `npx`, `pnpm exec`, `pnpx`, `npm exec`, `yarn`, `bunx` / `bun x`, `node` and `env`), and names
//! no reporter (`report_command`), so a check written plainly is read from the verbose reporter's lines; a run that
//! names its own reporter is read as that reporter prints. A run that starts vitest through a package script
//! (`npm test`, `pnpm vitest`) or a launcher `is_js_launcher` does not list is left as written, so it is read from the
//! default reporter, which names failed tests, and skipped ones only on indented lines under a failed file, which the
//! reader does not read.
//!
//! `yarn <name>` and `yarn run <name>` are read as starting the named word, since yarn 1 has no form that starts only
//! the program and passes the words through: where the project has a package script of that name, the script runs
//! first and is given the added words (seen live with yarn 1.22.22). `yarn exec` is left as written, because yarn's
//! own option parser takes the tool's options after it. `bun run <name>` and a bare `bun <name>` are left as written,
//! because a package script of that name runs first; `bunx` and `bun x` start only the program and are the certain
//! form. A run through any other launcher with no reader in `launched_at` runs whole, with no added reporting flag and
//! no `--failed` narrowing, so its receipt carries only the test names the run itself prints.
//!
//! The verbose reporter names each skipped (`↓`) and todo (`□`) test, so they are skipped entries. The default
//! reporter gives skipped tests as a count in its `Tests` summary, and names them only on the indented lines under a
//! failed file, by their own name, which the reader does not read; so a default run gives no skipped entries.

mod broken_phrases;
mod build_errors;
mod failed_block;
mod failed_block_read;
mod failed_command;
mod is_js_launcher;
mod json_string;
mod node_vitest_at;
mod package_workspaces;
mod pinning_files;
mod ran_no_tests;
mod reach_command;
mod reach_unplaced;
mod read_tests;
mod read_times;
mod report_command;
mod runner;
mod test_name;
mod verbose_entry;
mod vitest_probe_form;
mod vitest_probe_plan;
mod vitest_read;
mod vitest_verdict;
mod vitest_version_probe;
mod vitest_versions;
mod workspace_member;
mod yarn_bin_folders;

#[cfg(test)]
mod broken_phrases_tests;
#[cfg(test)]
mod build_errors_tests;
#[cfg(test)]
mod failed_command_tests;
#[cfg(test)]
mod json_string_tests;
#[cfg(test)]
mod node_vitest_at_tests;
#[cfg(test)]
mod package_workspaces_tests;
#[cfg(test)]
mod pinning_files_tests;
#[cfg(test)]
mod ran_no_tests_tests;
#[cfg(test)]
mod reach_command_tests;
#[cfg(test)]
mod read_tests_tests;
#[cfg(test)]
mod read_times_tests;
#[cfg(test)]
mod report_command_tests;
#[cfg(test)]
mod test_name_tests;
#[cfg(test)]
mod vitest_probe_form_tests;
#[cfg(test)]
mod vitest_probe_plan_tests;
#[cfg(test)]
mod vitest_verdict_tests;
#[cfg(test)]
mod vitest_version_probe_tests;
#[cfg(test)]
mod vitest_versions_tests;
#[cfg(test)]
mod workspace_member_tests;
#[cfg(test)]
mod yarn_bin_folders_tests;

pub use broken_phrases::BROKEN_PHRASES;
pub use build_errors::build_errors;
pub use failed_command::failed_command;
pub(crate) use node_vitest_at::node_vitest_at;
pub use pinning_files::pinning_files;
pub use ran_no_tests::ran_no_tests;
pub use read_tests::read_tests;
pub(crate) use report_command::report_command;
pub(crate) use runner::RUNNER;
pub use vitest_verdict::vitest_verdict;
