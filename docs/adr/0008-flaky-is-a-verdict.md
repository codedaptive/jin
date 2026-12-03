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
- **Section 13, the same day** (asked by Coord-receipts). A `--reach` base receipt must be `proven`, or `flaky`
  where flaky counts for the check, so the base follows the same rule as every other answer.
- **Sections 9 and 11, 2026-12-03** (asked by runners, through Orc-Jin).
  - A test that the test tool itself retried to a pass in the same run is `flaky` too, as nextest, surefire, Vitest
    and pytest-rerunfailures do.
  - It is listed with its first failed attempt's place and message. It makes the check `flaky` unless a test failed.
  - Where the tool's output doesn't show the failed attempt, the test reads as passed.
  - Why: Bob's words were a check that "fails and then passes on retry". Every reader had turned a tool's own retry
    into a plain pass, which hid flaky tests in cli's acceptance run.
- **Section 20.** Acceptance item 33 is added.

## Why
A pass that needed a second try is weaker evidence than a clean pass, and calling it `proven` hid that from every
caller that reads only the verdict. codeteam's landings will refuse `flaky`.

Answering later runs from a flaky receipt keeps Bob's rule from ADR 0001 ("avoid looping and deferrals"): the flake is
recorded once and stands until the code changes or someone asks for `--fresh`.

No exit code covered this outcome. The family spec (`CLI-SPEC-codechi.md` section 4) leaves codes from 3 up to each
tool, as long as no such outcome is read as clean, so `flaky` gets 7.
