# cjin acceptance

These program tests call the release binary through its command line. Each case
creates and removes its own Git repository and Jin state. Cargo fixtures share a build target. Only
those disposable repositories receive Git commits. No test opens Jin's store.

Run from the workspace root on the worker Mac with Git, Cargo and pytest for
`/opt/homebrew/bin/python3` available. The runner passes the absolute binary
path and toolchain homes through the fresh test home. The outer runner builds
this package alone. The fixtures use their own `jin.toml` files.

```sh
export PATH=/opt/homebrew/bin:$HOME/.cargo/bin:$PATH RUSTC_WRAPPER=
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=$HOME/devlop/jin-jB/target-jB
export RUSTUP_HOME="$HOME/.rustup" CARGO_HOME="$HOME/.cargo"
cargo build --release -p cjin
cargo build -p cjin-acceptance --example batch-drive
mkdir -p "$CARGO_TARGET_DIR/target/fixtures"
export CJIN_BIN="$CARGO_TARGET_DIR/release/cjin"
"$CARGO_TARGET_DIR/debug/examples/batch-drive" || exit $?
"$CARGO_TARGET_DIR/debug/examples/batch-drive" python || exit $?
export CJIN_CONFIG="$PWD/crates/cjin-acceptance/jin.toml"
export CJIN_STATE_DIR="$CARGO_TARGET_DIR/cjin-state"
while :; do
    "$CJIN_BIN" prove --record
    code=$?
    [ "$code" = 5 ] || break
done
"$CJIN_BIN" prove
cargo check --workspace --tests
```

The worktrees live under `$CARGO_TARGET_DIR/target/fixtures` because the tracer ignores
system temporary folders. Keep the worker target outside those folders.
The driver warms the shared Cargo target in that folder. Each case assigns
a distinct package version so crates with the same name stay independent.

The driver runs the 61-test edit and 121-test merged tip through release cjin.
It checks every selected ID against the plan, each exit and the final commit gate.
Run it for Rust and Python before the suite. Nesting a whole batch inside one libtest case puts
60 traced processes under a single 30-second deadline. As separate proofs,
each test has its own deadline. The suite also checks both plans with both runners.

[CONDITIONS.md](CONDITIONS.md) maps the checks to the approved draft 25.
A failed assertion includes the child report. The recording output shows
failures in detail. An unchanged proof can answer them from its store.
