# Contributing to Code Chi Jin

Open an issue to report a problem or discuss a larger change. For a test
selection problem, include the smallest edit that reproduces it, the runner
configuration, the platform, the output of `cjin --version` and the command
you used. Explain which tests you expected Jin to select and what it selected.
Remove secrets and private paths from any output you share.

Report security problems through the
[private reporting channel](SECURITY.md#reporting-a-vulnerability).

## Set up the workspace

Use Git, Make and stable Rust with Cargo. Keep a checkout of `ccsrvlib`
beside Jin so Cargo can resolve the local `ccsrv-db` dependency declared in
[the command's manifest](crates/cjin/Cargo.toml). Run `make check` at the
workspace root to type-check the workspace and its targets. Follow the
[source installation instructions](README.md#install) to install `cjin`.

## Follow a proof through the code

| Step | Where to look |
| --- | --- |
| Parse a command and open the working tree or a commit | [Command line](crates/cjin/src) and [Git adapter](crates/cjin-repo-git/src) |
| Read runner settings and list the tests | [Configuration](crates/cjin-config/src), [test identities](crates/cjin-cases/src) and [discovery](crates/cjin-discovery/src) |
| Compare recorded inputs with their current values and choose tests | [Input evaluation](crates/cjin-evaluator/src), [comparison](crates/cjin-diff/src) and [selection](crates/cjin-plan/src) |
| Group cases by file and start the selected work | [Batches](crates/cjin-batch/src), [Cargo](crates/cjin-runner-cargo/src) and [pytest](crates/cjin-runner-pytest/src) |
| Follow child processes and record file access | [Execution](crates/cjin-execution/src), [tracing adapter](crates/cjin-tracer-procio/src) and [process tracing](crates/procio) |
| Save inputs and outcomes, then explain the result | [Storage interface](crates/cjin-store/src), [database](crates/cjin-store-db/src), [feedback](crates/cjin-feedback/src) and [reports](crates/cjin-report/src) |

## Check a change

Start with the smallest example that distinguishes the intended behavior.
For example, when changing file grouping, check that cases with different
outcomes keep their own result IDs and that a partial report cannot pass
the other cases. See the [batch examples](crates/cjin-batch/tests/files.rs)
and the [recording guide](docs/jJ-recording-spec.md).

For an end-to-end check, use a disposable Git repository with a committed
`jin.toml` and the relevant runner. The [acceptance fixtures](crates/cjin-acceptance/tests/acceptance)
show how to set one up for Rust or Python. The [acceptance configuration](crates/cjin-acceptance/jin.toml)
is a working example of a Cargo runner. The fixtures use `CJIN_BIN` to
locate the executable under test and `CJIN_STATE_DIR` to keep each
repository's database separate.

1. Run `cjin prove --record`. Whenever a command exits with `5`, repeat
   it to finish the remaining batches.
2. Change one input. Compare `cjin prove --plan` with `cjin prove --json`.
   Check both the tests that ran and the ones Jin answered from storage.
3. Restore the original input. Use `cjin proven` to check that the earlier
   results match again. Use `cjin proven HEAD` to check the committed tree.

For changes to command output, check the human-readable message, JSON fields
and exit code together. The [command tests](crates/cjin/tests/json) exercise
these interfaces.

## Send a pull request

Keep each change focused. Explain the behavior it changes, include a regression
test and describe how you checked it. Keep test data local and clean up any
temporary repositories or child processes the test creates.

Contributions use the [MIT license](LICENSE).
