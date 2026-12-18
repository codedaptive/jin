# Jin by hand

For one case only: a fix to Jin, or to a tool whose fault stops Jin, where a step the fix must pass is run by Jin and
fails the same way without the fix (house rule METHOD-bootstrap-bypass-2026-12-18). First try going back to the last
working ccjin (recipe 3, way back). Do only the blocked step by hand. Label every result "by hand", keep the output,
and once the fix is installed run the same step through Jin again.

## 1. Run tests without Jin

1. Name what you run against: `git rev-parse HEAD` and the tool's version (`cargo --version`, `python3 -m pytest
   --version`, `swift --version`).
2. Run from the top of the repository, with output kept:
   - Rust: `cargo test --locked -p <crate>` for each crate of the zone (the `paths` of its `[[zone]]` in
     `jin.toml`). One target: add `--test <target>`. One test: add `-- <name> --exact`.
   - Python: `python3 -m pytest -p no:cacheprovider --rootdir=. <test files or node ids>`.
   - Swift: `swift test --package-path <root>` for the runner root that holds the tests (its `Package.swift`). One
     test: add `--filter <Target>.<Class>/<test>`.
3. Pipe each run into a file (`2>&1 | tee <scratch>/<name>.by-hand.log`). The log, the commit and the tool version
   are the evidence. A failing test is a failure; never set it aside.

Way back: nothing on disk changed. Once the fix is installed, run `ccjin prove --level <level>` and keep its receipt.

## 2. Keep stored results out, or clear them

Jin's state folder is `$CJIN_STATE_DIR`, else `$XDG_STATE_HOME/ccjin`, else `~/.local/state/ccjin`. A repository's
results are in `<id>.db` there (with `<id>.db-wal` and `<id>.db-shm`), where `<id>` is the repository's lowest root
commit: `git rev-list --max-parents=0 HEAD | sort | head -1`. Every clone and worktree of the repository shares it.

1. For one run that must neither read nor change stored results (hand evidence): make an empty folder and run with
   `CJIN_STATE_DIR=<that folder>`. Nothing else is touched.
2. To clear a repository's stored results: wait until no ccjin runs in it, then move, never delete:
   `mv <state>/<id>.db <state>/<id>.db.aside-<date>`, and the same for `<id>.db-wal` and `<id>.db-shm`. The next run
   starts an empty store and runs what it needs.

Way back for step 2: wait until no ccjin runs, move the new `<id>.db*` files aside, and move the `.aside-<date>`
files back to their names.

## 3. Build and install ccjin from one commit

1. Record what you replace: `ccjin --version` and `shasum -a 256 ~/.local/lib/ccjin/ccjin`.
2. Build clean in a scratch folder, never in a working checkout:
   `git -C ~/devlop/jin archive <commit> | tar -x -C <scratch>/src`, then
   `CJIN_BUILD=<first 12 of commit> CARGO_TARGET_DIR=<scratch>/target cargo build --release --locked -p cjin --bin cjin --manifest-path <scratch>/src/Cargo.toml`.
3. `<scratch>/target/release/cjin --version` prints `cjin <version> (<first 12 of commit>)`.
4. Install beside the old one, then swap: `cp ~/.local/lib/ccjin/ccjin ~/.local/lib/ccjin/ccjin.prev`,
   `cp <scratch>/target/release/cjin ~/.local/lib/ccjin/ccjin.new`, `mv ~/.local/lib/ccjin/ccjin.new ~/.local/lib/ccjin/ccjin`.
   Never write over `/opt/homebrew/bin/ccjin` (a link to that file) or a codeteam-slot wrapper.
5. `ccjin --version` shows the new build.
6. On omega: the same steps; install the plain binary, with no wrapper.
7. Tell the other teams' orchestrators that the shared ccjin changed, with the version.

Way back: `mv ~/.local/lib/ccjin/ccjin.prev ~/.local/lib/ccjin/ccjin` (on each machine), then `ccjin --version` shows
the version you recorded in step 1.
