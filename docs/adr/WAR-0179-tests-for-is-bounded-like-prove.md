# WAR-0179: `tests-for` is bounded like `prove`
- **Date:** 2026-12-19. **Was:** ADR 0179. **Decided by:** Designer-Jin, on Orc-Jin's #13227 (cli #13221, sev 1); option (a).

## What it works around, and why
`tests-for` checks stored results before it answers.
Rule 9.26 now gives that check the same 60 seconds as `prove` has (rule 10.13).
Past the deadline, the tests not yet checked are left out and counted once.
The exit stays 0.
A `check-deadline` line goes to the fault log.

## What could go wrong while it stays in
The ADR's own cost: "On a large store, a `tests-for` that reaches its deadline gives a partial list and says so."
Kong's reading of rule 9.26: "`tests-for` leaves tests out and exits 0."
The user, or a script, takes a partial list as every test for the file and runs only those.
Only the count line says tests were left out.
This WAR rests on WAR 0138.

## The proper fix, and its owner
Make the check cheap: find stored results by the file's content hash.
Give a partial list its own exit code, or a `--json` field such as `complete: false`.
Owner: cli.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed in part.
- `crates/cjin/src/verbs/tests_for.rs`: tests are left out and counted, and the answer always exits 0.
- `crates/cjin/src/with_store.rs`: opens the store with the call's deadline (`db.with_deadline(call.deadline())`).
- `crates/cjin/src/store_call/saying.rs`: the deadline is `Deadline::DEFAULT`.

Not confirmed: `tests-for` leaving unchecked tests out past the 60 seconds and writing the `check-deadline` line.
`tests_for.rs` has no deadline handling of its own and does not use `BoundedRows`.
