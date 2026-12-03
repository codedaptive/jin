# 0008: Flaky is a verdict of its own

- Date: 2026-12-02
- Decided by: Bob (through creator: "A check that fails and then passes on retry becomes 'proven'. Make it its own
  verdict, 'flaky', with a per-check or per-run setting for whether flaky counts"). The mechanics are Designer-Jin's.
  This replaces "the check is `proven`" in ADR 0001; the single rerun stays as it was.

## What changed in the spec
- **Section 9.** New verdict `flaky`: every test passed in the end, but at least one passed only when rerun alone. It
  counts as proven only where the check sets `flaky_ok = true` or the caller passes `--flaky-ok`.
  - It answers later runs, as `failed` does, so a flaky check is not run again and again until it happens to pass.
  - New exit code 7: a check is flaky and flaky does not count for it. In the order of codes it comes after 4 and
    before 6, with its own next step.
  - The pstack mapping now places `flaky`.
- **Section 4.** New field `flaky_ok`. It is not part of the check's definition, so setting it runs nothing again.
- **Section 6.** `--flaky-ok` is added to `run`, `status` and `proven`.
- **Sections 7, 8 and 12.** For a dispute, `flaky` counts as a pass: beside `failed` the check is `disputed`, and
  beside `proven` the newer receipt stands. Across platforms the check is `flaky` when no platform is `failed` and one
  is `flaky`. `ccjin proven` reads `flaky_ok` from the commit's `jin.toml`.
- **Section 11.** When every rerun test passes, the check is now `flaky`, not `proven`.
- **Section 20.** Acceptance item 33 is added.
- **Section 13, the same day** (asked by Coord-receipts; decided by Designer-Jin). A `--reach` base receipt must be
  `proven`, or `flaky` where flaky counts for the check, so the base follows the same rule as every other answer.
- **Sections 9 and 11, 2026-12-03** (asked by runners, through Orc-Jin; decided by Designer-Jin).
  - A test that the test tool itself retried to a pass in the same run is `flaky` too, as nextest, surefire, Vitest
    and pytest-rerunfailures do.
  - It is listed with its first failed attempt's place and message. It makes the check `flaky` unless a test failed.
  - Where the tool's output doesn't show the failed attempt, the test reads as passed.
  - Why: Bob's words were a check that "fails and then passes on retry". Every reader had turned a tool's own retry
    into a plain pass, which hid flaky tests in cli's acceptance run.
- **Sections 7, 11 and 14, later on 2026-12-03** (asked by runners, through Orc-Jin; decided by Designer-Jin).
  - A tool's mark that a pass came after a retry shows the retry, even with no failed attempt printed: nextest's
    `FLAKY 2/3`, which it prints only after a failed try, and Vitest's `(retry x2)` on a passing test.
    pytest-rerunfailures' `RERUN` line is a failed attempt. The entry's place and message are given where the output
    shows them.
  - Runners asked to drop Vitest and pytest-rerunfailures from the list until their readers exist. Designer-Jin kept
    them: the Vitest reader already reads the `(retry x<n>)` mark and cuts it from the name, and the pytest reader
    passes over `RERUN` and reads the later `PASSED` as a plain pass. Either way a retried test would be shown as
    proven, the very thing this rule stops.
  - A `flaky` receipt reproduces as a dispute reads it: `flaky` is a pass, so it agrees with a `proven` or `flaky`
    second run, and a `proven` receipt agrees with a `flaky` one. Section 14 had named only `proven` and `failed`,
    so a flaky receipt never reproduced.
- **Section 14, the same day** (asked by receipts, through Orc-Jin; decided by Designer-Jin). `ccjin reproduce`'s exit
  code answers whether the receipt reproduced: 0 when it agreed and 1 when it did not, after section 9's codes for a
  run with nothing to compare (5, 3, 4). A `failed` or `flaky` second run that agrees exits 0. Its reply shows the
  verdict and the flaky tests, and exit 7 is not used. Why: the spec gave reproduce no exit code of its own. Once
  `flaky` agreed with `proven`, a flaky rerun of a proven receipt went from exit 1 to exit 0, and nothing said whether
  exit 7 applied. The code already answered a `failed` receipt that reproduced with 0.

## Why
A pass that needed a second try is weaker evidence than a clean pass, and calling it `proven` hid that from every
caller that reads only the verdict. codeteam's landings will refuse `flaky`.

Answering later runs from a flaky receipt keeps Bob's rule from ADR 0001 ("avoid looping and deferrals"): the flake is
recorded once and stands until the code changes or someone asks for `--fresh`.

No exit code covered this outcome. The family spec (`CLI-SPEC-codechi.md` section 4) leaves codes from 3 up to each
tool, as long as no such outcome is read as clean, so `flaky` gets 7.
