# 0247: which earlier records are missing, and a store set aside

- **Date:** 2026-12-24
- **Decided by:** creator (#27489, #27490), with Orc-Jin asking for each case by name (#27492). Spec text by
  Designer-Jin. It extends ADR 0246.

## What changed

- **Rule 4.13: a pass recorded before its runner recorded a kind of input is missing,** and its test runs fresh. A
  failure, error or dispute recorded before then stays. It counts as having read every input of that kind, as before.
- **Rule 12.3's opening no longer drops an older database's receipts.** Jin drops and rewrites nothing an earlier Jin
  stored to fit its own form. A receipt or result it cannot read as written is missing.
- **Rule 12.3 names each case.**
  - **Missing, so the test runs fresh:**
    - a pass from before a kind of input was recorded;
    - a listing kept in an earlier form, such as the old two-field inventory row, whose root is listed again;
    - any result, receipt, input set or build record in a form this Jin does not read.
  - **Read as written, needing no change:**
    - a receipt with no commits, which rule 6.3 never compares (4.8);
    - an old-style skip, told from an error by its kept output (4.23, 12.5);
    - a result with no tool versions, which counts as current under 12.5, so the 14-to-15 `version_sets` rows need no
      upgrade.
- **A store set aside.** A store of schema 2 to 4, or one whose next schema step would rewrite records:
  - Jin leaves it as it is, reads nothing from it, keeps its results in a new store beside it, and names it once by
    its path.
  - Its disputes, failures and errors, findings and reasons stay in it unchanged.
  - The old block-by-block reading of schema 2 to 4 and its deletion of undecodable blocks go.
- **One change to a set-aside store remains:** rule 8.6's. A variable value kept in it is replaced by its digest.

## Why

- **A missing record costs only a rerun.** It is never a pass (rules 4.20, 6.7 and 12.5).
- **Creator #27490 drops conversions and forbids changing live stores.** A store set aside is changed in no other
  way, so its records that cannot be remade are kept, though no longer read. That is no demonstrated loss to escalate
  unless such a store is found holding them.
- **A schema step that only adds a table or a column changes no record,** so it stays an ordinary step.
- **Why the three kinds read as written need no change:** none of them is converted, and turning any of them into a
  missing record would add work and reruns for nothing.
- **Why the 8.6 exception stays:** a store must never keep the value of a caller's variable. Leaving it would keep a
  possible secret on disk. This is a security reason, and it is put to creator in the message that lands this ADR.

## What it costs

- **Store:** set-aside detection and a new store beside the old one. The legacy reading of schema 2 to 4 is removed.
  The receipt drop on open goes. The two-field inventory row reads as missing. `version_sets` is added as a table
  with no row upgrade.
- **Core:** in rule 4.13, a pass missing a kind of input becomes missing.
- **Reports:** the line naming a store set aside.
