# 0114: A tracer fault in a build, or in a whole trace

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on runners' three cases (#11762). It takes runners' pick for the second case and
  corrects the first and third.

## What changed

Rule 11.5 gains a paragraph. Its rule for a fault in the tracer holds for every program Jin traces, the steps of a
build included, and for a trace that fails as a whole.
- **A build whose trace lost reads** (`ReadLost` in a Cargo build) is used. Its tests run, their results are kept, and
  the program is named.
- **A tracer that cannot start, or a trace Jin cannot read,** is a fault in the tracer. The run goes on untraced, and
  the fault is named.
- **A tracer the system does not let trace** is the system's protection. The run goes on untraced, and nothing is
  named as a fault.

## Why

- **The rule already said "a program or process".** Runners read it as covering tests alone. The steps of a build are
  processes the tracer traces, and a lost read there is the same fault as in a test.
- **Untraced is a path Jin already takes.** SwiftPM runs untraced, and its tests keep their results. A tracer that
  does not start leaves Jin exactly there. That is a slower path, so it is not something Jin cannot go around (exit 4).
- **Rule 14.6 removed every refusal.** An incomplete Cargo build trace still made its root unlistable
  (`cjin-runner-cargo/src/rebuild.rs:77-81`), and a tracer that could not start ended the call
  (`cjin-execution/src/lib.rs:79`).
- **The fault is not hidden.** Each call names it once, and the fault log takes its line (rule 13.5), so the tracer is
  mended at its source.

## What it costs

Reads the tracer lost cover nothing. A change to an input only they would have recorded does not make the results
stale, until the tracer is mended. This is the cost rule 11.5 already accepts for a test.
