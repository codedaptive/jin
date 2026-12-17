# Contributing to Code Chi Jin

Open an issue to report a problem or discuss a larger change. For a test
selection problem, include the smallest edit that reproduces it, the `jin.toml`, the platform, the output of `cjin --version` and the command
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

## Find your way around

The [specification](docs/spec/SPEC-jin.md) gives every rule, numbered. Each crate under `crates/` holds one part of
it, behind its own contract.

## Check a change

Start with the smallest example that distinguishes the intended behavior.

For an end-to-end check, use a disposable Git repository indexed by Ting, with a committed `jin.toml` that lists its
`levels` and zones, and test files that declare their level. The [acceptance fixtures](crates/cjin-acceptance/tests)
show how to set one up. The fixtures use `CJIN_BIN` to locate the executable under test and `CJIN_STATE_DIR` to keep
each repository's database separate. The acceptance suite runs a Ting of its own: every `ccting` and `cjin` it starts
gets `CCTING_STATE_DIR` under the suite's target folder, and when the run ends it stops only that server, never the
machine's. Do the same when you check a change by hand on a machine where other work uses Ting.

1. Edit one file. Compare `cjin prove --level <word> --plan` with `cjin prove --level <word>`. Check which tests ran
   and which held from a receipt.
2. Run the same `prove` again. Nothing should run.
3. Use `cjin proven --level <word>` to check the receipts with nothing run.

For changes to command output, check the human-readable message, JSON fields
and exit code together. The [command tests](crates/cjin/tests) exercise
these interfaces.

## Send a pull request

Keep each change focused. Explain the behavior it changes, include a regression
test and describe how you checked it. Keep test data local and clean up any
temporary repositories or child processes the test creates.

Contributions use the [MIT license](LICENSE).
