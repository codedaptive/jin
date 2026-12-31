# WAR-0070: A picked test id that no listing names
- **Date:** 2026-12-17. **Was:** ADR 0070. **Decided by:** Designer-Jin; Dan asked (creator #10405, Orc-Dan #35329), Orc-Jin brought it (#10406); amended the same day at Coord-core's request (#10685).

## What it works around, and why
Before this rule, `prove` refused with exit 3 when a picked test id was named by no listing.
pytest generates parameter ids, so an edit can make a picked id go though its file is still there.
Dan's full run was about 12,000 tests and 264 minutes per folder, so each refusal was costly.
Rule 6.8 now drops the picked id.
In its place it picks the tests of that file that the listing names and that have no stored result.
The call goes on.

## What could go wrong while it stays in
The id was picked because a change reaches it, and it is not run.
Nothing ties the dropped id to the tests picked in its place. The ADR's own cost says: "The pairing is not one-to-one".
When the file lists no test without a stored result, nothing runs in its place.
The user is then told the level is proven, with exit 0, while the test picked for the change was dropped and nothing ran for it.
One named line is the only sign.
The ADR also names this cost: "More can run than the edit touched".
WAR 0120 and WAR 0190 rest on this one.

## The proper fix, and its owner
Key a parametrised case by its test function, so a gone id reruns that function's listed cases.
Owner: core (the pick and the drop are in `crates/cjin-procedure`).
If the listing must carry each id's test function, that part is runners'.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-procedure/src/dropped.rs`: `Dropped::record` writes the line "was picked (...), but no listing names it now, though its file ... is there and did not change: it is dropped from the picks". The line ends "picked in its place: ..." or "its file lists no test without a stored result, so nothing runs in its place". `Run::dropped` in the same file builds the drop from `missing_by_file` and `self.replacements`.

Not read: `crates/cjin-procedure/src/replacements.rs`, which `Run::dropped` calls.
