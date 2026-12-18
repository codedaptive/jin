# 0081: An absent path in the build folder, and the forms of a protected program

- **Date:** 2026-12-18
- **Decided by:** Orc-Jin, for the hotfix, from the tracing refusals that Wuji's and Tao's tests met (creator #10810,
  Orc-Jin #10812). Orc-Jin asked Designer-Jin for the text (#10813). Designer-Jin wrote the forms into rule 11.5 and
  kept the line between a protected program and a fault in the tracer that ADR 0072 drew.

## What changed

- **Rule 11.8:** a read under the build folder of a path that is not on disk and that git does not track is no input.
  It is never attributed and never refused. A file git tracks that a sparse folder leaves out is not this case (rule
  4.9).
- **Rule 11.5** names the three forms of a protected program seen so far on macOS:
  - entitlements the system guards (`ssh-keygen`, `codesign`, `dart`);
  - a signed copy that Jin made to see a program's reads, which did not load the tracer (`xcrun`);
  - a program signed with the hardened runtime that the tracer could not be injected into (an Xcode beta's
    `xcodebuild`).

  A program the tracer could not be injected into, whose signature does not keep the tracer out, stays a fault in the
  tracer, and its test is held back as before.

## Why

- **The absent path.** One of Wuji's tests (G7) was refused for a stat of `target/debug/git`. A program lookup on the
  `PATH` tries each folder in turn, and `target/debug` was one of them. Nothing is at that path, so nothing could change
  the test's result through it. Attributing it to a unit is impossible, since no unit made it. Refusing it stopped a
  test that does nothing unusual.
- **Not a left-out file.** A path git tracks is never absent to Jin: in a sparse folder it is its index entry (rule
  4.9), and the sparse rules there decide what happens to a test that reads it.
- **The forms of a protected program.** Rule 11.5 already covered a program that the system protects from tracing,
  and the tracer's own reasons already say so: `Protected` is "a program the system protects (SIP ..., or a hardened
  binary)" (`crates/procio/src/unseen_why.rs`).
  - Entitlements and the signed copy are reported as `(Protected)` today (`crates/cjin-tracer-procio/src/lib.rs`).
  - A hardened program outside the folders the system guards is reported as `NotInjected`. The tracer cannot tell it
    from a child that ended before it loaded the tracer.
  - Naming the hardened runtime puts the Xcode beta's `xcodebuild` on the protected side by what its signature
    does, not by the word the tracer reports.
- **Why not every `NotInjected`.** ADR 0072 kept a child the tracer should see, and did not, as a fault in the
  tracer. Counting every `NotInjected` as protected would hide those faults: such a test's reads would go unobserved
  without anyone knowing why. A program's signature says whether the system kept the tracer out, so that is the line.

## What it costs

- **A path that appears later is not watched.** A test that probed an absent path in the build folder does not go
  stale when a later build creates a file there. A program lookup that finds a new program first is such a case.
- **Jin has to read a signature to place a `NotInjected` program.** That is work in the tracer or the runner that the
  code on develop does not do: it tells a hardened program apart only inside the guarded folders.
