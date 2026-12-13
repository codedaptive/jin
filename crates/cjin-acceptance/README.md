# cjin acceptance

These program tests call the release binary through its command line. Each case
creates and removes its own Git repository, build output and Jin state. Only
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
mkdir -p "$CARGO_TARGET_DIR/target/fixtures"
export CJIN_BIN="$CARGO_TARGET_DIR/release/cjin"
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
The parent ignores nested build output. Each child receives a private target
beside its worktree to keep same-named fixture crates independent.

[CONDITIONS.md](CONDITIONS.md) maps the checks to the approved draft 25.
A failed assertion includes the child report. The recording output shows
failures in detail. An unchanged proof can answer them from its store.
