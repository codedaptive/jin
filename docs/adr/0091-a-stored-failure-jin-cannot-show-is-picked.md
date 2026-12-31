# 0091: A stored failure Jin cannot show is picked

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Kong's findings #13903 and #13920 and Orc-Jin's #13894. Shipped as hotfixes on
  `running/2.0.15`. This ADR retires WAR-0091 under the same number (Bob via creator #13719).

## What changed

- **Rule 6.7:** it spares only a test with no stored result Jin knows of. A test whose newest stored result is, or may
  be, a failure, error or dispute that Jin cannot show answers now is picked wherever its node is in scope, whether or
  not the change reaches it. That covers a newest record Jin cannot read or use, and a newest failure, error or dispute
  that no longer holds. No receipt is written for its node until it has a result Jin can read and that holds.
- **Rule 12.3, a record:** an unreadable record's test is picked even where the change does not reach it. What can
  still be read of a record Jin cannot use only adds to selection. An outcome in it that reads as a pass never spares
  its test.
- **Rule 12.3, the whole store:** a store Jin cannot use as a whole cannot say which tests hold a stored failure, so
  the call makes a wide run in the zones the change touches (rule 7.8), with no stored result holding. That covers a
  database it cannot open, one a newer Jin wrote, a lock it cannot take, or reads past their deadline. Met after the
  picks, the call goes wide from there.
- **Rule 7.8, what it says:** the size line and the last line say `full set, store not used: <reason>`, the store's
  form of `full set, Ting not used`.
- **Rule 12.5:** retention keeps each test's newest failure, error or dispute, whatever code or versions made it.

## Why

WAR-0091 made what the store cannot use missing, and ran it fresh. Its premise was that missing can only make Jin
run more. Kong showed that holds only for a test that is picked. Rule 6.7 left alone an unreached test with no
stored result, so a stored failure Jin could not read stopped answering, its test was not run, and the user was told
exit 0 past a recorded failure. A failure now stops answering only when a run of its test replaces it, or `forget`
clears it.

## What it costs

- A test with an unreadable newest record runs in every call whose scope holds its node, until it has a result that
  holds.
- A store Jin cannot use makes a wide run in the zones the change touches, where before it ran only the picked tests.
