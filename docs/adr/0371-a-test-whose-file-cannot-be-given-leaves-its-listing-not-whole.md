# 0371: A test whose file cannot be given leaves its listing not whole

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#44840; store 0484154c, Orc #44786). Bob may overturn it.

## What changed

- **Rule 15.9 gains a bullet: a file it cannot give.** When the runners cannot give a listed test's file, the
  root's listing cannot be read whole.
  - It is the tool fault `listing-incomplete` (rule 11.6), naming the test and the runners' reason.
  - Nothing of that listing is kept. Its tests are unknown, never absent.
  - No test is ever kept without its file.
  - Told to stop while giving it, Jin ends as rule 10.10 says.

## Why

Since rule 15.9 forbids any zone to build a case's file itself, discovery now asks the runners for each test's file
when it keeps a fresh listing. The SPEC did not say what an error there means. There were two readings:

- **Keep the listing without that test's file.** The test then has no file to match against changed files, so a
  change to its file could leave it unselected. The prune would also drop its time, since nothing links it. A wrong
  selection is the error Jin exists to prevent.
- **Refuse the listing.** Rule 11.6 already calls a listing Jin cannot read whole, such as one with a line it cannot
  read, the tool fault `listing-incomplete`, and says its tests are unknown, never absent. A listed test Jin cannot
  place is the same case.

The second is safe and needs no new outcome. A stop stays a stop, as for any listing (rules 10.10 and 11.6).

## What it costs

- One test the runners cannot place makes its whole root unknown for that call. Each such case points to a runner
  defect, and the line names the test and the reason so it can be fixed.
- The exit and feedback tables already carry `listing-incomplete`; no row is added.
