# cjin acceptance

These program tests call the release binary through its command line. Each case
creates and removes its own Git repository and Jin state. Each Cargo fixture has its own build folder (Jin never waits for another cjin on a shared one). Only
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
mkdir -p crates/cjin-acceptance/target/fixtures
export CJIN_BIN="$CARGO_TARGET_DIR/release/cjin"
make test-one DIR=crates/cjin-acceptance GROUP=integration
```

The worktrees live under `crates/cjin-acceptance/target/fixtures`. The outer
Cargo runner checks every read under its own target against the test build.
Keep fixture builds and the release executable used by nested tests outside
that build's artifacts.
Each case assigns a distinct package version so crates with the same name stay independent. Ting (`ccting` on
`PATH`, or `CJIN_CCTING`) indexes each fixture before each `prove` and `proven`; the fixture's `.ccting/` is kept out
of its commits.

The suite never touches the machine's Ting server. Every `ccting` and `cjin` the fixture starts gets
`CCTING_STATE_DIR=crates/cjin-acceptance/target/ting`, so the suite's Ting server is one of its own, started there by
the first `ccting` call. When the last fixture of the run is dropped, the fixture stops that server, and only that one:
`ccting daemon --stop` is never run against any other state folder.

[CONDITIONS.md](CONDITIONS.md) maps the checks to the approved draft 25.
A failed assertion includes the child report. The recording output shows
failures in detail. An unchanged proof can answer them from its store.
