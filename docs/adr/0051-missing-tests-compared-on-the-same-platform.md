# 0051: Missing tests are found by comparing runs on the same platform

- **Date:** 2026-12-10
- **Decided by:** Designer-Jin, while the owner is away, on the runners lane's question (#8807, from Kong's review of
  runners-req137). The runners lane picked showing a cross-platform difference as gone; this ADR corrects that pick.

## What changed in the spec

Section 7, "The list of test names travels too":
- A run's tests are compared with the list in the check's latest whole-run receipt on the same platform. A receipt
  from another platform is never used.
- When there is no receipt on that platform, the run says it had no earlier list to compare with.
- Tests found missing are shown beside the verdict and never change it. The code already did this; the spec now says
  so.

## Why

The list of missing tests is there to catch a test that quietly stopped running (section 1, item 7: "tests that ran
last time and did not run this time"). A check's set of tests can differ by platform for good reason: a test built only
for unix, or one that needs `sh`, `awk` or a dangling symlink. runners-validation runs 4 cases on unix and 2 on
Windows. If a Windows run were compared with a macOS receipt, every Windows run after a macOS one would list the two
unix cases as missing. That report would come back every time, readers would learn to ignore it, and a test that
really went missing would be lost among the expected ones.

Section 7 already keeps one receipt standing for each check and platform. Comparing within a platform fits that, and
"last time" means the last time on that platform.

## What it costs

The first run of a check on a new platform has nothing to compare with, even where another platform has a list.
That is no change from the first run anywhere.
