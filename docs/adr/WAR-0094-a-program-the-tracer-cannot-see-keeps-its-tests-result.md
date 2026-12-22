# WAR-0094: A program the tracer cannot see keeps its test's result
- **Date:** 2026-12-18. **Was:** ADR 0094. **Decided by:** Bob, as house rule 3: "Untraceable program: keep the result and label it."; Jin's creator named it a fast fix (#11226); Orc-Jin asked for the spec line (#11250); Designer-Jin wrote it.

## What it works around, and why
The case was ccvcslib's `prove --level zut` on Jin 2.0.13.
One test was held because "the tracer could not see .../tools/sleep (ReadLost)", and the call ended with exit 4.
Fourteen tests rerun their own test program filtered to a helper. Each got the error "the runner did not run exactly <test>".
Rule 11.5 now says a program the tracer could not see, through a fault of its own, no longer holds its test.
The result is stored. The program is named once with the tracer's reason.
Rule 5.10 says a test run alone by name is judged by the run Jin started.

## What could go wrong while it stays in
The ADR's own cost: "A result can stand without some of its reads. An edit to a file that only the unseen program read does not make that result stale".
Kong's reading of rules 11.5 and 5.10: "An untraced program keeps its result; only the reads it hid go unobserved."
The user is told the test is proven from a stored pass, after a file only the unseen program read was changed.
Tracer faults show only as the named line and the fault log count (rule 13.5, ADR 0093).

## The proper fix, and its owner
Mend the tracer.
Until then, a result with lost reads takes the widest cover, as ADRs 0126 and 0144 do.
Owner: runners.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-execution/src/check.rs`: writes "{id}: the tracer could not see {}. Its reads are unknown." and returns it as a fault to name. It holds the test only for an edited file or a refusal.
- `crates/cjin-execution/src/execute.rs`: `Ok(Some(fault)) => faulted(&fault)`. The fault is named and the result is returned.
