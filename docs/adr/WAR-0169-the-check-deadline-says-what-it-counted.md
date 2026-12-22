# WAR-0169: The listing walk counts against the check deadline
- **Date:** 2026-12-19. **Was:** ADR 0169. **Decided by:** Designer-Jin, on Orc-Jin's #12993 (decision check-deadline, core #12984, omega fix 4bf46e7a and cb7de669).

## What it works around, and why
This WAR covers one sentence of the 10.13 row: "The listing walk counts against the budget".
The rest of ADR 0169 stays a decision: the deadline line says the count of results the call had to check and the seconds of checking, and what is unchecked stays missing for the rest of the call.
The walk that reads kept listings spends the same 60 seconds as the check of stored results (WAR 0138).
So the deadline is reached sooner, and more stored results are left unchecked.

## What could go wrong while it stays in
Kong's reading of rule 10.13: "The listing walk spends the same 60 seconds; more is left unchecked: the hole above."
An unchecked result can be a stored failure.
Rule 6.7 leaves alone a test with no stored result that the change does not reach, so the unreached test is not run.
The user is told exit 0 past a recorded failure.
The ADR's own cost: rows left unchecked run fresh or list afresh in that call.
This WAR rests on WAR 0138.

## The proper fix, and its owner
The fix is already in the spec on branch running/2.0.15 (commit 3448d262).
- The new paragraph of rule 6.7 never spares a test whose newest result is a failure, error or dispute that does not hold now, and names the case: "the check of stored results reached its deadline before it (rule 10.13)".
- The check-deadline row of rule 10.13 gains: "a test whose unchecked newest result is or may be a failure, error or dispute is picked (rule 6.7)".
Beyond the spec, make the walk cheap: keep what the last walk found, and check only what changed.
The code at stack/cleanup still has the old behaviour. The code on running/2.0.15 was not read.
Owner: core.

## The files that implement it
Paths are at branch stack/cleanup. The WAR part is confirmed by reading the code.
- `crates/cjin-procedure/src/bounded_rows_source.rs`: line 45, `self.timed(|| self.rows.list_rows(root))`. The listing walk is timed against the same budget.
- `crates/cjin-procedure/src/bounded_rows.rs`: `timed` adds the time to what the check has spent.

The same file's `deadline()` returns `CheckDeadline` with the counts and seconds. That is the decision part.
