# 0300: Proven works from HEAD, and a killed listing is not kept

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41236: proven-base, signal-killed-listing) and Coord-core (#41276:
  proven and files no runner covers). Bob may overturn it.

## What changed

- **Rule 9.7:** `proven` takes no base. It compares no change, and a node with no receipt does not hold. The one
  commit it works from is `HEAD`, which picks each zone's receipt (rule 6.3), resolved once by the program
  (rule 15.13).
- **Rule 9.7:** `proven` names no file that no runner covers (rule 11.9), and such a file fails no node on its own.
- **Rule 9.7:** in a repository with no commit yet, `proven` names every node asked for as not holding and exits 1,
  without reading the store (Coord-cli #41282).
- **Rule 11.6:** a listing, or a build it needs, that a signal Jin did not send ended is used for its own call and
  never kept. It is still a stop with `signal <name>` as its cause. The item on kept Cargo builds names the exception.

## Why

- **Proven.** A base answers "against what is the change taken" (rule 6.3). `proven` takes no change: it answers
  from receipts alone, so it has nothing to diff. Calling `HEAD` its base would invite a later reader to diff
  against it.
- **Proven and files no runner covers.** Rule 11.9 names such a file in `prove` and `--plan`, which take a change.
  `proven` takes none, and the receipt already carries the answer: a node holding such a changed file never has a
  receipt written, and a change to the file after a receipt breaks that receipt's match. Naming the file before the
  walk would also name files in zones the walk never reaches.
- **Proven with no commit.** Rule 12.6 already treats a `HEAD` that names no commit as a state, not a failed git
  call, so it is no `git` fault. Rule 6.3 picks a receipt written at `HEAD` or a commit it descends from, and never
  one that records no commit, so no receipt can answer: every node is not proven. Exit 0 would claim the nodes hold.
- **The killed listing.** Rule 11.6 keeps a failed listing only when the files it read explain the failure, since a
  kept failure answers until one of those files changes. A signal from outside Jin (a user, the system running out
  of memory) is a cause no compared file holds, and the same code may list cleanly next time. Kept, it would answer
  "fails" after the cause was gone. That is the reason 11.6 already gives for never keeping a tool fault. How the call
  ends does not change: rule 11.6 already makes such a signal the build failing.

## What it costs

Core drops the no-runner lines from `proven`, with the test that expects them. Runners already uses a killed listing
without keeping it, and the program already resolves `HEAD` for `proven`.
