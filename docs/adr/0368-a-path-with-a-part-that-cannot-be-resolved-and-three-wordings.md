# 0368: A path with a part that cannot be resolved, and three wordings

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Coord-runners (#44233, after #44182 and #44184; #43983) and Orc-Jin (#44176).
  Bob may overturn it.

## What changed

- **Rule 15.8, new bullet "A part that cannot be resolved":** where a part cannot be resolved for an error rule 4.25
  does not call absent, the named variant gives the path resolved up to that part, then that part onward as given, in
  plain form, and says it did not resolve. A traced or named read of it is kept under that form as unreadable, and a
  write to it is named by it. It is never dropped and never a read the trace lost. A caller that is not reading a
  trace may still take the error. Inside or outside is judged on the plain form first, so an undeclared outside path
  gives no row.
- **Rule 10.10, "What ends after the signal counts as ended":** every end counts by when Jin first sees it, a test
  run's root that exited before the signal but is first seen exited at or after it included.
- **Rule 11.5 and the feedback table:** the line for a program the tracer could not see names the tests whose results
  stand or, for a listing, the root it was listing.
- **Rule 15.15:** the listing answer cites rule 11.6's bullet "A listing answers only where what it read is the same",
  not rule 11.6 as a whole, whose opening is about tests that cannot be listed.

## Why

15.8 gave a form for missing parts but none for a part that fails for another reason, so a traced read of such a path
was either dropped or faulted the whole step. Both lose a read the trace saw. Rule 4.25 already makes such a path
unreadable; it needed a name to be kept under, and the missing-parts form is the natural one. The 10.10 sentence
states the principle Designer #43985 relied on, so the next case needs no question. The two wording fixes were
review findings on kept-file-roles (develop 536166bd).

## What it costs

plain-path gains a function that gives the partial form with a mark; `key` keeps its error for callers that are not
reading a trace. Cargo's re-keying and procio's Windows parser use the new function. The rest is wording.
