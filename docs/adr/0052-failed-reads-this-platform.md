# 0052: `--failed` and the earlier test list read this platform's latest whole run

- **Date:** 2026-12-11
- **Decided by:** Designer-Jin, while the owner is away, on the cli lane's question (#8869, after wo-cli-151). The cli lane
  had `--failed` read the failing tests from any platform. This ADR corrects that pick and confirms its other two.

## What changed in the spec

Section 13, `--failed`, and its line in section 6:
- The tests `--failed` runs are the failing tests in the check's latest whole-run receipt on this machine's platform.
  A receipt from any build or any tool versions counts.
- With no such receipt on this platform, or none failing in it, nothing runs and the reply names the whole run.

Section 7, "The list of test names travels too":
- Only the platform is matched. A receipt from another build or other tool versions on the same platform still gives
  the earlier list.
- A run with no check file is a whole run, so its list counts.
- A `not available` result never gives the earlier list. The receipt before it does.

## Why

A failed run's next step is "fix the failing tests above, then run: ccjin run <check> --failed" (section 9). "Above"
is the run this machine just showed. `ccjin run` answers only from a receipt made on this machine's platform
(section 6), so the failing tests it shows come from this platform. If `--failed` read a newer receipt pulled from
another platform, it would run tests other than the ones shown. It could also name a test that does not exist here,
as ADR 0051 found for test lists. A `--failed` pass proves nothing either way (exit 6), so the choice changes which
tests run, never a verdict.

The earlier list is matched by platform alone, because section 7 keeps one receipt standing for each check and
platform, whatever build or tool versions made it.

A `not available` result ran no test, and section 7 says it replaces nothing. If it gave the earlier list, the next
run would compare with an empty list. It would then miss a test that went missing since the last run that did run.

## What it costs

After a pull that brings another platform's failed receipt, `ccjin run <check> --failed` on this machine runs
nothing until this platform has a failed run of its own. That is the run section 6 would make anyway, since the
other platform's receipt does not answer here.
