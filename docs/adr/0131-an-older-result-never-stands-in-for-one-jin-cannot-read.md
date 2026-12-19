# 0131: An older result never stands in for one Jin cannot read

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-store's #12459 (findings from Kong and review on store a5830632 and
  6f887439). This corrects Designer-Jin's #12069, which said that the older row then stands and select picks the
  test.

## What changed

- **Rule 12.3** gains a bullet. When a test's newest result is one Jin cannot read or use, the test's result is
  missing, even where an older result of the same test can be read.
  - The older result neither holds, nor spares the test (6.6), nor answers for it as an ignored test (6.9).
  - What can still be read of the newer record only adds to selection: where its rows name a changed file, the test
    is picked.

## Why

- **#12069 was wrong on both of its claims.** Once the store passed over a key whose input sets were gone, the older
  key became the newest one, and two things followed:
  - select dropped a test whose only link to the changed file was the gone key's rows, so the test was lost (severity
    1);
  - spareable, unrun_ignored and stored let an older pass spare a test, or answer for an ignored one (severity 2).
  "Select picks the test, the safe side" did not hold.
- **The older result is out of date.** The test ran again after it, and that later run may have failed. Letting the
  older pass answer could hide that failure. 12.3 already says what Jin cannot read is missing and its tests run
  fresh, and this bullet says that nothing else fills the gap.
- **Readable rows may only add runs.** A row of the unreadable record that names a changed file is evidence that the
  test read that file. Using it to pick the test can only add a run, never spare one.

## What it costs

The store must tell the procedure that a test's newest key is unusable, not answer silently with an older key. That
is one more value per test in the batched answer, and no extra query.

## Amended 2026-12-19

On Orc-Jin's #12610 (decision replacements-unusable, Kong on core 08bb92c0). Rule 6.8 picks, in a gone test's place,
only tests with no stored result of any kind, and passes over one whose result merely no longer answers. A test whose
newest result Jin cannot read has no result it can read, so in 6.8 it counts as having none and may be picked in a
gone test's place. Picking it only adds a run, as everything else in this ADR does.
