# Code Chi Jin 2.0

**Prove only what changed.** Jin runs new tests and tests whose inputs have changed.
It remembers what each test compiled or read, along with the result. If you change
a fixture, Jin can pick the tests that used it. If you undo the edit, Jin can reuse
the earlier results.

A test is **proven** when its inputs match a recorded pass and no matching result
contradicts it. Jin remembers failures too. Asking again on the same inputs gives
you the same failure. If Jin cannot tell which tests to run, it reports the
cause instead of running the whole suite.

macOS | Linux | Windows

[Install](#install) · [First run](#first-run) · [Commands](#commands) ·
[Recording guide](docs/jJ-recording-spec.md) · [Agent guide](AI_START_HERE.md)

## Install

Use Git and a stable Rust toolchain with Cargo. Place a checkout of
`ccsrvlib` beside the Jin checkout. It supplies the `ccsrv-db` library
listed in [Jin's manifest](crates/cjin/Cargo.toml). Put Cargo's binary
directory on your `PATH`. From the root of the Jin workspace, install the
command-line program, `cjin`.

```sh
cargo install --locked --path crates/cjin
cjin --version
cjin --help
```

## First run

Start in a Git repository you trust, with at least one commit and its full
history. Jin uses the repository's build tools and test runners under your
account. Review the configuration, build scripts and tests before running them.

A **runner** lists tests and runs the ones Jin selects. In the repository's
`jin.toml`, give each runner a unique name, a kind and the directories where
it should look for tests. Paths start at the repository root.

For example, this configuration selects the Rust package that defines Jin's
batch limits. Replace the example path with your own Cargo package directories.

```toml
[[runner]]
name = "rust"
kind = "cargo"
roots = ["crates/cjin-limits"]
```

For Python, set `kind = "pytest"` and point `roots` at your test directories.
Set `program` to the Python interpreter that has pytest installed. It defaults
to `python3`. A mixed project can have both kinds of runner. Commit `jin.toml`
so Jin can also check the configuration at a particular commit.

Each root can carry a level, one word such as `zut`: write it as
`{ path = "crates/cjin-limits", level = "zut" }`. `cjin prove --level zut`
then proves only the roots of that level, and refuses when a root has no level.

A test with no stored result has not run yet, so the first `cjin prove` runs it.

```sh
cjin prove
```

Jin groups selected test cases by file for Cargo and pytest. Each case gets
its own result and shares the group's list of inputs. **If Jin exits with 5,
repeat the same command** to start the next batch. Jin keeps the results in
a local SQLite database shared by clones and worktrees of the repository
on this machine.

## After an edit

```sh
cjin prove --plan
cjin prove
```

The plan lists what would run and why. Preparing it can involve building
test binaries or collecting tests. The second command runs the selected
tests. In the summary, **answered** means Jin found a matching result, **ran**
means it executed the test, and **remaining** means the work is unfinished.
An unchanged tree can be proven with no tests run.

Before merging, check the exact commit you intend to merge. For the current
commit, use `HEAD`.

```sh
cjin proven HEAD
```

Jin reads the configuration and files from that commit and compares external
inputs with this machine. It runs no tests. If you have uncommitted edits,
use `cjin proven` without a commit to check the working tree.

## Commands

| Command | When to use it |
| --- | --- |
| `cjin prove --level <word>` | Prove only the test roots of that level. |
| `cjin prove --plan` | Preview the selection without running the selected tests. |
| `cjin prove` | Find new tests, match earlier results and run the tests that still need results. |
| `cjin proven [<commit>]` | Check whether every test has a matching, undisputed pass. |
| `cjin tests-for <file>...` | Find tests recorded against the current contents of one or more files. |
| `cjin show` or `cjin show --findings` | Inspect findings, saved failure output and the tests that read the most files. |
| `cjin show --gaps` | Find tracked source files with no recorded readers and see pending tests. |
| `cjin forget <test> --because "<reason>"` | Set aside matching results after diagnosing a machine-caused error or dispute. |

For example, `cjin tests-for crates/cjin-limits/src/lib.rs --json` looks up
the current file contents. A new edit may have no match yet. Use
`cjin prove --plan` to see which tests the edit selects. The `prove`, `proven`
and `tests-for` commands accept `--json` for scripts and coding agents.

## Reading the result

The table describes `prove`. The read-only check `proven` returns `0` for
a proven tree, `1` for missing proof and `4` when Jin cannot answer.

| Exit | Meaning and next step |
| --- | --- |
| `0` | The proof succeeded. A plan only previews work. |
| `1` | Proof is missing or a test failed, ended in error or has conflicting results. Inspect the named tests. |
| `3` | Jin refused part of the work. Resolve the cause it reports. |
| `4` | Jin could not complete the operation. Check the diagnostic for a tracing, configuration or database problem. |
| `5` | More work remains. Repeat the same command. |

A stored result goes stale only when its code or its test is edited. A new
compiler, tool, package or Python environment makes no result stale.

The [recording guide](docs/jJ-recording-spec.md) explains how Jin tracks
inputs and when to isolate cases.

## Project information

- [Contributing and workspace layout](CONTRIBUTING.md)
- [Private security reports](SECURITY.md#reporting-a-vulnerability)
- [MIT license](LICENSE) and [third-party notices](NOTICES)
