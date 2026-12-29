# cjin-runner-contract

Development contract. This test-only package exports no library API. The shared suite in `cjin-runner-contract/tests/` covers `cjin-runner-cargo`, `cjin-runner-pytest`, `cjin-runner-swift`, `runner-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Execution::kept_listing` | Editing a child's contents keeps the listing; creating and removing a child, creating a folder containing only bytecode, or creating and removing such a folder during the listing makes it pending. | `listing_names::*` |
| `Runner::list` | Cargo keeps the root listing when its own offline metadata call creates the untracked lock and the write and name events report it. | `cargo::own_lock_listing::cargo_listing_keeps_root_when_metadata_creates_its_lock` |
| `Runner::list, run` | An offline library runs one validated binary and a doctest through Procio. Compiled inputs are registered, ignored names listed apart (a picked one runs: SPEC-jin 6.9) and unknown names rejected. | `cargo_lists_and_runs_one_case` |
| `Runner::run` | Checks the validated copy, arguments, environment and working directory for a binary and a doctest. An unseen program refuses both. | `cargo_lists_and_runs_one_case` |
| `Runner::stored_file_of` | Cargo, Swift and the stand-in return no file for an unknown placement; Python returns its node file. No runner starts a program. | `stored_file_of_starts_no_program` |
| `Runner::list, run` | Python collects and runs a real node. Checks commands, version, unknown node and unseen program. | `pytest_lists_and_runs_one_node` |
| `Runner::list, run` | The stand-in lists and runs its case, rejects unknown ids and returns a refusal for an unseen reader. | `fake_lists_and_runs_one_case` |
| `Runner::list, run` | Swift lists an XCTest class (one test declared in an extension), a Swift Testing function and a parameterised one, each placed by Ting (ruling 58). An unknown id returns `RunError::Gone`. | `swift::untraced_run::swift_runs_xctest_and_swift_testing_untraced_by_exact_id` |
| `Runner::run, run_file` | Swift runs tests by exact id without tracing (ruling 59). Checks the covered sources, the mixed-verdict group (`check_group`), the build's jobs and scratch path. | `swift::untraced_run::swift_runs_xctest_and_swift_testing_untraced_by_exact_id` |
| `Runner::run` | An edit after the Swift build leaves the run pending. A rebuild in a different folder reports the parameterised test as failed when one argument fails. | `swift::rebuild::swift_reports_an_edit_after_the_build_as_pending_and_a_rebuild_fails` (validation) |
| `Runner::list, run` | A Swift test Ting cannot place is listed as its target's (ruling 81: its file the target's folder with a trailing `/`) and runs; a declaration in a resource is no placement. | `r81_a_test_ting_cannot_place_is_listed_as_its_targets_and_runs` |
| `Runner::run_file` | A pytest test whose own time passes 30 s is its error though its file's run finished. | `a_test_past_its_own_limit_is_its_error_though_its_files_run_finished` |
| `Runner::list, run` | Swift, on a stand-in `swift` driver (`swift/fake.rs`): ruling 82, a test listed, built and run through its runner root's manifest, never a nested one; what a target is built from leaves out what it excludes and follows a product named under its package's alias; a Swift Testing failure said on the console before the run was killed is kept; a failure reported while a source changed is kept for the code that was built. | `swift::k12::*` |
| `Runner::run, run_file` | pytest: a run of one test gives that test's own report, never another id's or the summary's count; a failure reported beside a result for an id not asked for is kept. | `python::results::*` |
| `Runner::run, run_file` | pytest: an assertion that fails before a teardown error is a failure with both messages, alone, in a file run and when the run ends early; a failure kept from a run whose scans are incomplete keeps what the tracer saw it read and says its scans were incomplete. | `python::k13::*` |
