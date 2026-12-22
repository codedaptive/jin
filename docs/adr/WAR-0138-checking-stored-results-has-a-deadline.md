# WAR-0138: Checking stored results has a deadline
- **Date:** 2026-12-19. **Was:** ADR 0138. **Decided by:** Designer-Jin, on creator's #12604 (urgent, moot on omega); amended 2026-12-19 by Bob (creator #12681, REQUIRED).

## What it works around, and why
On moot, on omega, `prove --level rit` spent 37 minutes at 99% CPU. It called `canonicalize` once per stored row.
Rule 10.13 gained a row: checking stored results has 60 seconds altogether.
Past that, what is not yet checked is missing. Its tests run fresh where picked, and no receipt answers from it.
Bob's amendment: confirmed results stand; each firing writes a `check-deadline` line to the fault log (rule 13.5); an acceptance case with 100,000 results.
The ADR says: "This is a backstop, not the fix. The fix is in the code: resolve each path once per call and cache it".

## What could go wrong while it stays in
Kong's reading of rules 10.13, 12.3 and 6.7: "Unchecked stored results are missing; the hole above."
An unchecked result can be a stored failure.
Rule 6.7 leaves alone a test with no stored result that the change does not reach, so the unreached test is not run.
The user is told exit 0 past a recorded failure, on a store too large to check in 60 seconds.
The ADR's own cost: on a very large store, a call past the deadline runs tests a full check would have spared.
WAR 0169, WAR 0179 and ADR 0181 rest on this one.

## The proper fix, and its owner
The fix is already in the spec on branch running/2.0.15 (commit 3448d262).
- The new paragraph of rule 6.7 never spares a test whose newest result is a failure, error or dispute that does not hold now, and names the case: "the check of stored results reached its deadline before it (rule 10.13)". The test is picked wherever its node is in scope.
- The check-deadline row of rule 10.13 gains: "a test whose unchecked newest result is or may be a failure, error or dispute is picked (rule 6.7)".
Beyond the spec, the code fix the ADR names is still owed: "resolve each path once per call and cache it".
The code at stack/cleanup still has the old behaviour. The code on running/2.0.15 was not read.
Owner: core.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-procedure/src/bounded_rows.rs`: `CHECK_BUDGET` is 60 seconds; `BoundedRows::check` answers `UNCHECKED` once the time spent reaches the budget.
- `crates/cjin-rows/src/lib.rs`: `pub const UNCHECKED: &str = "unchecked";`.
- `crates/cjin-procedure/src/holding_keys.rs` and `crates/cjin-procedure/src/file_present.rs`: read the unchecked mark.
- `crates/cjin-procedure/src/stored.rs`: a result with an unchecked row gives no stored answer.
- `crates/cjin-procedure/src/prove.rs`, `crates/cjin-procedure/src/proven.rs` and `crates/cjin/src/prove/prove.rs`: build the bounded check.
