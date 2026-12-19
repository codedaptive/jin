# 0119: A compile missing from the trace is built from its dependency file

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on runners' question (#11978). This sets aside runners' pick, which was to keep the
  missing trace a Fatal error unless the unit's compile ran under a protected program.

## What changed

Rule 11.5 gains a bullet beside the build whose trace lost reads. Cargo may say it compiled a unit while the trace
holds no compiler for it. That is a fault in the tracer unless the trace shows a protected program or a tool's sandbox
that started the compile. Other unseen programs in the same build do not explain it. The build is used. The unit is
built from what its compiler wrote down that it read, the `.d` file beside its output. Jin names the compiler, with
`no compiler trace` as the reason.

## Why

- **Never Fatal.** A missing trace is neither a failing test nor a failing build. Rule 11.5 already says that a fault
  in the tracer, the steps of a build included, never holds a test back and never ends the call (house rule 3, rule
  14.6).
- **A fault unless something ties it to protection.** Rule 11.5 makes a process the tracer could not see "for any other
  reason" a fault in the tracer. A protected program elsewhere in the build is not a reason for this compile to be
  missing. So no new tracer field is needed to tie the two. Without a trace that shows the tie, the compile is a
  fault, and it is named.
- **Not an empty input list.** Using the unit with no build reads at all would let a later edit to its sources leave
  its tests' results current. A stale pass could then answer. Rule 4.13 says a test is built from what the compiler
  read, and the compiler's `.d` file is its own list of what it read. Every file it names is an input, so the result
  can only go stale sooner, never later (rule 11.8).

## What it costs

A file the compiler read that it does not list in its `.d` file goes unobserved for that unit, as any read a faulty
trace lost does.
