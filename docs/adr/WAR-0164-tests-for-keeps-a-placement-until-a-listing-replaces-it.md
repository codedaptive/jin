# WAR-0164: `tests-for` keeps a placement until a listing replaces it
- **Date:** 2026-12-19. **Was:** ADR 0164. **Decided by:** Designer-Jin, on Coord-runners' #12910 (accept-rows-runners, Orc #12893, cli triage #12889); runners' option (a), limited to `tests-for`.

## What it works around, and why
`tests-for` places a test in a file from the newest listing.
Rule 9.26 now says that placement stands until a later listing replaces it, even when a file that listing read has changed.
A placement whose file is gone is not known.
The rule is limited to `tests-for`, which makes no listing of its own (WAR 0106).

## What could go wrong while it stays in
The ADR's own cost: "After a test moves to another file, `tests-for` names its old file until the next `prove` lists."
Kong's reading of rule 9.26: "`tests-for` names a file no longer holding the test, with exit 0."
The user, or a script, is told a test belongs to a file that no longer holds it, and is not told the test now belongs to its new file.
ADR 0177 rests on this WAR.

## The proper fix, and its owner
Mark a placement from a listing that no longer answers as "not current", in text and in `--json`.
Or say a listing is owed for that file.
Owner: cli, with runners where a kept place must say whether its listing still answers.

## The files that implement it
Paths are at branch stack/cleanup. Not confirmed. No implementing file is listed.
These two files were read:
- `crates/cjin-runner-cargo/src/kept_places.rs`: `kept_place` passes over a kept listing whose other rows are not current.
- `crates/cjin-runner-cargo/src/source.rs`: `placement` reads the placed file, then `kept_place`.
A placement kept after a file its listing read has changed was not found. The code read shows the opposite check.
