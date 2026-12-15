# How Jin 2.0 records tests

Run `cjin prove --record` after you [configure the runners](../README.md#first-recording).
Jin asks each runner to list its tests. Together those lists form the **inventory**.
Recording gives every test in the inventory an outcome on this machine and platform.
A recording can be complete even if a test failed.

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
Jin also flags slow tests and long chains of dependencies. To keep the findings
and omit the suggested fixes, set `recommendations = false` under `[feedback]`.

## What the Python environment fingerprint includes

A **fingerprint** is a hash that represents the Python environment. Jin
computes one for each pytest runner and shares it across that runner's
workers. It includes the interpreter executable and version, the order of
the directories Python searches for imports, installed package records
and file metadata. Jin still tracks files in the repository individually.

Jin checks the fingerprint again at the end of a proof. Changing interpreters,
installing a package or changing import order can affect all tests that use
that runner. If Jin reports that only the environment changed, explain the
change when you run the affected tests.

```sh
cjin prove --tool-changed --because "Changed the Python interpreter"
```

Jin's own release number is separate from test inputs. An upgrade can reuse
earlier results when they contain the required inputs. If Jin reports that
a previous recording lacks a Python fingerprint, resume with `cjin prove --record`.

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

## Finishing a recording

Jin records in batches with one worker by default. To record independent
files in parallel, set `CJIN_RECORD_JOBS` to a positive integer. Jin caps
the worker count at the parallelism the operating system reports. Ordinary
proofs and tool changes use one worker.

| Situation | What to do |
| --- | --- |
| Exit `5` or an interrupted recording | Repeat `cjin prove --record`. Jin reuses completed results that still match. |
| A runner could not finish listing tests | Fix the reported cause and resume. Jin keeps the source pending until it has a complete list. |
| A tracing fault affected one test | Check the diagnostic and correct the tracing problem. Other work can finish without giving that test a result. |
| A test failed | Inspect `cjin show`, fix the cause and run `cjin prove` once recording is complete. |

Use `cjin show --gaps` to see pending tests and source files that no recorded
test reads. Use `cjin proven` to check whether the working tree is proven
without starting tests.
