# jS verification

The branch is jS at ba0aa921 with uncommitted edits. The release build and final `cargo check --workspace --tests` both exited 0. The original spec, old Jin crates and temp-change detection are untouched.

The Rust and Python batch drivers exited 0, including both 61-case edits and 121-case merged changes through final commit proof. Their logs are drive-rust.log and drive-python.log.

## Recording runs

All test invocations used release cjin. See [the exit history](gates.txt) and [the run logs](gates/). An exit of 5 resumes recording. Build and test commands shared this checkout's target-jS directory. Duplicate run names in the history are successive attempts. The earlier attempts encountered an incomplete Xcode trace, a build directory lock deadline and a source edit during development. The combined suite with procio then recorded 288 of 433 before refusing a live child and a lost trace. See [procio findings](gates/procio.md) for the separate procio run.

A previous edit of fingerprint.py left the cached-import test held by Jin until an input changed. The runner contract run used a separately named copy of the release binary as CJIN_BIN. All 29 cases ran and passed, and the following proof answered all 29 with no launches. Both exits were 0. The original configuration then ran the remaining cached-import case successfully. Its full 231-case proof exited 1 on an earlier Python depth timeout. The depth test reads the local Git clone, including changing refs. Its explicit per_case retry also timed out. A request to forget that depth observation matched zero rows. The final full default grouping run used a separate identical copy of the release binary for nested calls, ensuring every test had to run again.

Acceptance recorded all 71 cases with nine 30-second deadline errors. Both record and proof exited 1. Logs were saved before using cjin forget with reasons only for the timed-out observations. Seven of nine passed on retry. The two remaining cases were the equal-name Cargo package and Rust child-refusal checks. The retries used the same tests and limits.

## Evidence

- [Test conditions](tests.md)
- [Dan comparison](dan.md) and [Ting comparison](ting.md)
- [Measurement and selection rules](method.md)
- [Creator's proposed spec changes](spec-proposal.md)

The measurements and case IDs apply to these samples. Divergence findings use repository operations attributable to a case. Unattributed subprocess inputs remain in the full trace. The operating system can truncate long Rust thread names and make their attribution ambiguous. Cargo source grouping follows target metadata and conventional module paths. Nonstandard module paths can group with the enclosing source. This Mac did not exercise the Linux tracing branch.

## Final default cjin suite

The six recording exits were 5, 5, 5, 5, 5, 1. Proof exited 1 with all 231 answered. Of those cases, 225 passed and six timed out. Each had passed on this source in an earlier recording. The six earlier passes do not make the full rerun green.

| Test | Timeout | Earlier pass | Earlier log |
|---|---:|---:|---|
| products::a_release_image_cannot_stand_in_for_the_traced_product | 30.89s | 16.96s | suite-1.log |
| products::an_undeclared_script_read_reruns_both_launches | 30.73s | 11.63s | suite-1.log |
| products::evidence::a_doc_test_replaces_a_matching_unversioned_203_observation | 30.78s | 9.84s | suite-1.log |
| python::python_depth_warns_once_at_four_links_and_is_quiet_at_three | 30.81s | 13.55s | suite-1.log |
| cargo::cargo_lists_and_runs_one_case | 30.71s | 12.10s | contract-1.log |
| python::pytest_lists_and_runs_one_node | 30.47s | 3.77s | contract-1.log |

## Acceptance result

The resumed recording exited 5, 5, 5, 5, 1 and ordinary proof exited 1. Both subsequent retries exited 1 for record and proof. The last attempt recorded two timeouts again. The result is 69 passes and two deadline errors from 71. All three new acceptance cases passed. No test deadlines changed. The two errors remain unresolved.

| Case | Final duration |
|---|---:|
| identity::equal_names_in_two_cargo_packages_stay_apart | 30.50 s |
| outputs::child_refusal_waits_for_changed_input::rust | 30.80 s |

See gates/acceptance-recheck-1.log and gates/forget.log. Repeated counts in the forget log include observations already marked forgotten. The logs preserve the earlier attempts.
