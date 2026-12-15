# How Jin 2.0 records tests

Run `cjin prove` after you [configure the runners](../README.md#first-run).
Jin asks each runner to list its tests. Together those lists form the **inventory**.
A test with no stored result has not run yet, so `cjin prove` runs it.

## What makes a test run again

Jin records a list of inputs for each test, called its **registration**. It
stores the result of each run separately. On the next `cjin prove`, Jin checks
the current inputs against past registrations. A matching result can come
from another branch or worktree. New tests and tests without a match need a run.

- For Rust, Jin follows Cargo's build dependencies. A change to a local library,
  a source included at compile time or a file read by a build script can select
  tests in another package.
- During execution, Jin follows the test and its child processes. This **trace**
  records inputs such as imported modules, fixtures and directory listings.
  A lookup that found nothing can matter too. Adding a file at that path can
  change the next result.
- To pass an environment variable from your shell to the tests, list its name
  in the `caller_env` array before the first table in `jin.toml`. Jin tracks
  its value.

Jin checks the inputs again before reporting success. If you edit an input
during a run, let the edits finish and repeat the command.

## When cases share a process

By default, Jin records the selected cases in a pytest file together. It does
the same for Rust cases in the same source file and Cargo test target.
Rust documentation examples run separately.

Each case keeps its own name, outcome and result ID. Cases that run together
share the combined set of inputs. For example, if one case reads a fixture
and another does not, editing the fixture can initially select both. When
Jin detects that difference, it flags the file in `cjin show` and separates
the cases the next time a change selects them.

To give each case its own process from the start, add the test file's path
relative to the repository root to `per_case`. This example uses a test file
from the [README's Cargo package](../crates/cjin-limits/tests/conditions.rs).

```toml
[feedback]
per_case = ["crates/cjin-limits/tests/conditions.rs"]
```

Use this setting when cases need independent setup or read different data.
Changing the setting makes Jin check the cases again under the new policy.

If a small edit still selects many tests, inspect `cjin show`. A shared
build dependency or a fixture loaded by every case can explain the selection.
Jin also flags slow tests. To keep the findings
and omit the suggested fixes, set `recommendations = false` under `[feedback]`.

## What never makes a test run again

A stored result goes stale only when its code or its test is edited. Files
and programs outside the repository, tool versions, the lock file, the
toolchain pin and the Python environment are not inputs: a new compiler,
tool or package makes no result stale.

## How Jin traces programs on macOS

macOS protects some programs from tracing. Jin checks a short list of
system utilities first. Programs such as `uname`, `ps` and `launchctl` query
system state without reading project files. Jin records their executable
paths and lets them run in place without tracing their internal reads.
Jin calls these programs **accepted unseen**.

For other programs, Jin can substitute a traceable tool or make a **traced
copy**. For an eligible system program or a program protected by the macOS
hardened runtime, Jin signs a private copy for this machine and runs that
copy. It tracks the original program by content and makes a new copy when
the original changes. The installed executable stays untouched.

A program that requires special permissions in its signature (entitlements)
can prevent copying. If Jin cannot account for the program, it leaves the
affected work pending and identifies the program in the diagnostic.

## Finishing a run

| Situation | What to do |
| --- | --- |
| Exit `5` or an interrupted run | Repeat `cjin prove`. Jin reuses completed results that still match. |
| A runner could not finish listing tests | Fix the reported cause and resume. Jin keeps the source pending until it has a complete list. |
| A tracing fault affected one test | Check the diagnostic and correct the tracing problem. Other work can finish without giving that test a result. |
| A test failed | Inspect `cjin show`, fix the cause and run `cjin prove` again. |

Use `cjin show --gaps` to see pending tests and source files that no recorded
test reads. Use `cjin proven` to check whether the working tree is proven
without starting tests.
