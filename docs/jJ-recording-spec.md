# Proposed amendments to Jin 2.0 draft 25

## Sections 4, 6.2 and 9 — Recording concurrency

Each test runs alone in its own process with its own trace, scratch home,
temporary directory and deadline. Plain `prove` and `--tool-changed` run
one test at a time. Only `prove --record` may run tests concurrently.
Use one worker per performance core, falling back to the available processor
count when the OS does not report performance cores. A positive integer
in `CJIN_RECORD_JOBS` may lower the count. Set it to 1 for serial recording.

Select the same batch in the same order, with the same 60-test, five-minute
estimate and six-minute wall limits. Check for 30 seconds remaining before
each launch. In the detail rules’ section 5, replace “One unit at a time” for recording.
Keep each unit’s own event barrier and give each overlapping test every
file event since its own start.
Hold shared Cargo outputs until all their users have finished. Publish
observations and newly learned program identities in selection order. On a changed input or fatal fault, stop
dispatching, wait for running tests and keep only the completed prefix before
the stop. Refusing one test leaves its peers eligible.

## Sections 6.1 and 8 — Listing refusals

A local listing refusal leaves that source pending with its reason. Report
known test names as unproven. If no names are available, name the source.
Never save a partial inventory or answer from a stale one. Continue listing
and running other sources. A protected program is a refusal (3), a damaged
trace is a fault (4), and a tracer that cannot start stops the invocation.
Retry the source on the next proof. No recording completes while any
source is pending.

## Sections 10 and 14 — Compatibility

Jin's release version is never an input. Reuse every matching observation
whose evidence still proves the required inputs. When an input rule changes
and the earlier evidence cannot establish it, give one line naming the rule
and the number of otherwise answered tests reopened. Count each test once.
Keep the old records. Distinguish an incomplete recording from a fresh store
and give the command to resume it.
