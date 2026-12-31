# 0192: A test finds the caller's toolchain

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on creator's #13503 (Tao, build 2). It is the designer's call, as creator asked.

## What changed

- **Rule 8.6** gains a bullet, "Where the tools are."
  - A test runs with a scratch home folder, and gets no other caller variable unless `caller_env` names it.
  - `PATH` is kept, and so is where the runner's toolchain lives. Under Cargo that is `CARGO_HOME` and
    `RUSTUP_HOME`: the caller's values, or the defaults under the caller's own home folder.
  - These locate tools, so they are no input. Listing them under `caller_env` is still allowed.

## Why

- **A false stop.** With a scratch home folder and no `RUSTUP_HOME`, a test that runs `cargo` or `clippy` through
  rustup fails because rustup cannot choose a toolchain. That is a failing test (exit 1) caused by Jin's environment,
  not by the code, which is the false stop house rule 3 forbids. Every Rust repository whose tests start `cargo`
  would meet it, so it is not something each repository should have to discover and fix through `caller_env`.
- **Jin's builds already have them.** The Cargo runner gives its own builds these two (`validated_copy.rs`). A test
  that sees a different toolchain from the build that made it is the worse surprise.
- **They are tools, not inputs.** Rule 8.1 says tools and compilers never make a result stale. Their tests answer for
  them, and rule 12.5 records their versions. A toolchain's location is where those tools live, like `PATH`.
- **The scratch home still does its job.** It keeps the caller's own files and settings away from the test. A
  toolchain folder is not one of those.
- **Not a list for every tool.** A runner keeps only the locations it already gives its own builds. A pytest
  repository whose tests start `cargo` lists the two names under `caller_env`, which is what `caller_env` is for.

## What it costs

A test that runs `cargo` can reach the caller's real Cargo folder, with its registry cache and any saved credentials.
Jin's builds already do. A repository that wants its tests kept from them runs them without `cargo`, or sets its own
`CARGO_HOME` inside the test.
