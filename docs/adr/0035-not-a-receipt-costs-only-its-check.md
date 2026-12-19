# 0035: A file that is not a receipt costs only its own check

- Date: 2026-12-09
- Decided by: the owner (question J-NOT-A-RECEIPT, option (c), relayed by creator #7630), from tessera's request through
  Orc-Jin #7170. The owner put it first, to be released.

## What changed in the spec
- **Section 7, a new paragraph, "A file that is not a receipt".** A file in a receipt's place,
  `validation/jin/<folder>/<name>.json`, whose text is not a receipt or does not match its name answers nothing and is
  never passed over as absent. Only the check whose folder holds it pays:
  - `ccjin status`, `ccjin proven` and `ccjin show` answer that check `unproven` (6), with why naming the file;
  - `ccjin run` does not run that check: it names the file and exits 2;
  - every other check is answered and run as usual;
  - `ccjin checks` still names every such file and exits 2;
  - one in a folder no declared check owns costs no check anything.
- **Section 7, the `id` row** points to that paragraph.
- **Section 6, `ccjin show`.** Given a check whose folder holds such a file, it exits 6, naming the file.
- **Section 9, exit 2.** A file that is not a receipt is exit 2 only for `ccjin checks`, and for `ccjin run` of the
  check whose folder holds it. Before, any such file made every verb exit 2.
- **Section 20, acceptance item 16.** With such a file in place, `ccjin status` answers its check `unproven`, naming
  the file, and every other check as before.

## Why
- **The old rule stopped every lane.** One damaged file, such as a receipt a text merge broke (ADR 0034), made
  `ccjin status` exit 2 in every folder of the repository, so no lane could read what was proven.
- **Never passed over as absent.** The other choice on the table was to pass the file over, with a warning. That can
  make a check more proven: the file may be its check's newest attempt, or name receipts that attempt replaced, and
  without it an older pass stands again (section 7, "One receipt standing for each check and platform"). Calling its check `unproven` can
  only cost a run.
- **Only its check.** A file in one check's folder says nothing about any other check's receipts, so the others
  answer as usual.
- **`ccjin run` still refuses that check.** A run would write a new newest receipt beside a file nobody has looked
  at. The file is evidence of something gone wrong, such as a merge, and a person or a merge tool settles it first.
- **`ccjin checks` is unchanged.** Its work is to check every receipt file, and a harness runs it at a gate.
