# 0174: Which caller_env names are refused

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on core's #13094 (env-inputs). It takes both of core's picks.

## What changed

Rule 8.6's "Which names" bullet:

- **Names a runner also reads for its build count.** A listed `RUSTFLAGS`, `CARGO_PROFILE_*` or other compiler name
  counts like any other listed name. No carve-out.
- **Only names Jin sets for every test run are refused** (such as `TMPDIR`). A name Jin sets or clears only for its
  builds (11.10), such as `CARGO_TARGET_DIR` or `RUSTC_WRAPPER`, is allowed: the test runs with the caller's value.

## Why

- **No carve-out.** The repository listed the name on purpose. The runner reading it for the build as well means a
  change can count twice, and twice is no worse than once: the result is stale either way. A carve-out would let a
  listed name change with nothing rerun, the very thing Bob's rule forbids. Jin's own `jin.toml` lists
  `RUSTC_WRAPPER`.
- **Refuse only what never reaches the test.** ADR 0059's reason for refusing a name was that the run sees Jin's value,
  not the caller's, so recording the caller's would key on something the test never saw. That holds for names Jin sets
  on every test run. It does not hold for names Jin changes only for its own builds, since the test process gets the
  caller's value.
- **The refused list is the code's.** The `bad-config` message names the refused name, so the spec does not need to
  list them all.

## What it costs

None. Core builds it this way.
