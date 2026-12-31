# WAR-0192: The caller's Cargo folder is read by a test but is no input
- **Date:** 2026-12-19. **Was:** ADR 0192. **Decided by:** Designer-Jin, on creator's #13503 (Tao, build 2).

## What it works around, and why
This WAR covers one part of ADR 0192: the claim that what the caller's Cargo folder holds is no input.
The rest stays a decision: a test finds the caller's toolchain, which removes the false stop of rustup with no `RUSTUP_HOME`.
Rule 8.6 has the bullet "Where the tools are".
The home is a scratch home and `PATH` is kept.
Under Cargo, `CARGO_HOME` and `RUSTUP_HOME` are the caller's values, or the defaults under the caller's home.
The rule says: "These locate tools, so they are no input."
A test that runs `cargo` reads more than tools there: the folder's config and credentials.

## What could go wrong while it stays in
The ADR's own cost: "A test that runs `cargo` can reach the caller's real Cargo folder, with its registry cache and any saved credentials."
Kong's reading of rules 8.1 and 8.6: the folder's config and credentials are read by the test but declared "no input".
A change in `~/.cargo/config.toml` leaves a stored pass standing.
The user is told the test is proven after a change that can alter how it builds or runs.

## The proper fix, and its owner
Keep the locations, but make the folder's config an input.
Or keep the folder isolated unless `caller_env` names it.
Owner: runners.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed in part.
- `crates/cjin-runner-cargo/src/validated_copy.rs`: `toolchain_env` (line 37) gives `CARGO_HOME` and `RUSTUP_HOME` the caller's values, or `.cargo` and `.rustup` under the caller's home.
- `crates/cjin-runner-cargo/src/rebuild.rs`: line 93 starts the environment from `toolchain_env()`.

Not confirmed: where a test's own run gets these values.
Not confirmed: that the folder's contents are kept out of the inputs.
