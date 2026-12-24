# cjin acceptance

These program tests call the release binary through its command line. Each case
creates and removes its own Git repository and Jin state. Each Cargo fixture has its own build folder (Jin never waits for another cjin on a shared one). Only
those disposable repositories receive Git commits. No test opens Jin's store.

Run from the workspace root on the worker Mac with Git, Cargo and a `python3` with pytest on `PATH`; each pytest
fixture is given that program's absolute path. The runner passes the absolute binary
path and toolchain homes through the fresh test home. The outer runner builds
this package alone. The fixtures use their own `jin.toml` files.

```sh
export PATH=/opt/homebrew/bin:$HOME/.cargo/bin:$PATH RUSTC_WRAPPER=
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=$HOME/devlop/jin-jB/target-jB
export RUSTUP_HOME="$HOME/.rustup" CARGO_HOME="$HOME/.cargo"
cargo build --release -p cjin
export CJIN_BIN="$CARGO_TARGET_DIR/release/cjin"
make test-one DIR=crates/cjin-acceptance GROUP=validation
```

Each fixture lives in its own temporary folder under the system temporary directory (`TMPDIR`), removed when the
case ends. The outer
Cargo runner checks every read under its own target against the test build.
Keep fixture builds and the release executable used by nested tests outside
that build's artifacts.
Each case assigns a distinct package version so crates with the same name stay independent. Ting (`ccting` on
`PATH`, or `CJIN_CCTING`) indexes each fixture before each `prove` and `proven`; the fixture's `.ccting/` is kept out
of its commits.

Each fixture gets its own `ScratchTing` with a private temporary folder. Every `ccting` and `cjin` it starts gets
`HOME` and `CCTING_STATE_DIR` inside that folder, so each fixture has its own Ting server and never touches the
machine's Ting server. When the fixture is dropped, it runs `ccting daemon --stop` against its own state folder only.

[CONDITIONS.md](CONDITIONS.md) maps the checks to the approved draft 25.
A failed assertion includes the child report. The recording output shows
failures in detail. An unchanged proof can answer them from its store.
