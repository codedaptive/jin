# 0159: Library validation is a protection

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #12842 (tao-not-injected, Orc #12823, Tao blocked). It takes
  runners' pick for the naming. It turns down their reading that an unprotected program the tracer cannot enter holds
  its test.

## What changed

- **Rule 11.5's list of protections** gains a fourth form: library validation.
  - That means a program whose signature lets the system load only libraries signed by the same team or by Apple.
  - Such a program refuses Jin's ad-hoc-signed tracer library, so the tracer cannot be injected into it.

## Why

- **The `xcodebuild` Tao meets carries library validation without the hardened runtime.** The system then refuses the
  tracer for the same reason as the hardened runtime: the signature keeps it out. 11.5 defines protection by that
  cause ("a program whose signature keeps the tracer out"), so naming the form keeps the list in step with the
  definition.
- **The naming matters; the result does not depend on it.** Either way the test runs and its result is kept.
  - A protected program goes on the "not observed" line.
  - An unprotected program the tracer could not enter is a fault in the tracer. It is named with its reason, such as
    `NotInjected`, and its result is still kept.
  - 11.5 says "A fault in the tracer never holds its test back either (house rule 3)", and 11.5 with 12.2 says no
    stored result holds a test back (ADR 0129). My earlier answers #10490 and #10813, which said an unprotected
    `NotInjected` holds its test, came before house rule 3 and are replaced by that text. `check.rs:12-45` returning
    Pending is the bug.

## What it costs

None.
