# WAR-0081: An absent path in the build folder, and the forms of a protected program
- **Date:** 2026-12-18. **Was:** ADR 0081. **Decided by:** Orc-Jin for the hotfix (creator #10810, Orc-Jin #10812); Orc-Jin asked Designer-Jin for the text (#10813).

## What it works around, and why
Wuji's G7 was stopped by a stat of `target/debug/git`, a path in the build folder that is not on disk and not tracked.
Rule 11.8 now says such a read is no input. It is never attributed and never refused.
Rule 11.5 names three forms of protected program:
- one with entitlements (`ssh-keygen`, `codesign`, `dart`);
- a signed copy that did not load the tracer (`xcrun`);
- one with a hardened runtime (Xcode beta's `xcodebuild`).
Any other `NotInjected` stays a tracer fault.

## What could go wrong while it stays in
The ADR's own cost: "A path that appears later is not watched".
A test that looked for the path and did not find it keeps its stored result after the path is made. The user is told the test is proven where it would now meet a different file set.
A hardened-runtime program's reads are dropped, as in WAR 0072. A file only that program read can change, and the stored pass still answers.

## The proper fix, and its owner
Record the absent path as an input that goes stale when the path appears. ADR 0160 already says: "A stat of an untracked path is an input like any".
For a hardened-runtime program, widen the cover instead of dropping its reads.
Owner: runners.

## The files that implement it
Paths are at branch stack/cleanup. Both parts are confirmed by reading the code.

The absent path:
- `crates/cjin-runner-cargo/src/absent_untracked.rs`: decides that a build-folder path is not on disk and not tracked.
- `crates/cjin-runner-cargo/src/build_files.rs`: in `classify`, the first arm `_ if absent(&file) => {}` gives the read no input and no fault.
- `crates/cjin-runner-cargo/src/provenance.rs` and `crates/cjin-runner-cargo/src/artifacts.rs`: use the same check.

The forms of a protected program:
- `crates/cjin-tracer/src/protected_program.rs`: the forms read as protected.
- `crates/cjin-tracer-procio/src/lib.rs`: an unseen program with a tool copy, and `UnseenWhy::Protected` or `UnseenWhy::NotInjected`, is written with " (Protected)"; the default reason is "the signed copy did not load the tracer".
- `crates/procio/src/trace/macos/protect_hardened.rs`: a `NotInjected` program that the system protects becomes `UnseenWhy::Protected`.
- `crates/procio/src/trace/macos/system_protects.rs`: line 12 answers yes for a hardened runtime or library validation.
- `crates/procio/src/unseen_why.rs`: the reasons.
