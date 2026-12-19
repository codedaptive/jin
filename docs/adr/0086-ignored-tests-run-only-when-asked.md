# 0086: Ignored tests run only when asked

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Orc-Jin's request (#11063), after Jin's creator passed on moot's block (#11060).
  Moot's coordinator could not run one ignored live integration test and get a result from Jin. `prove` had no way
  to pass `--ignored`, and Jin listed the test as "marked ignored and never run", so the run ran nothing. The spec
  said nothing about ignored tests. Under the house rule that tests run only through Jin, a test marked ignored could
  never be run anywhere.

## What changed

Rule 6.9 is new, with `prove --include-ignored`.

- A test that its tool runs only when asked (Cargo's `#[ignore]`) is ignored. Without the option it is never picked,
  run or waited for, and the run says how many there are and names the option. No receipt counts one or stands on one.
- With the option, ignored tests in scope are picked by the usual rules, at their file's declared level. One with no
  stored result is picked as well. So one ignored test runs on demand with `--include-ignored --zone <its zone>`.
- Its pass is stored and holds like any. Its failure is stored as its error. A run that cannot reach its live
  service therefore records an error, which `forget` clears once the service is back.
- With the option, a receipt answers for its node only when every ignored test in scope there has a stored pass that
  still answers; otherwise the node is looked into, and rule 4.8 names this exception. Core asked (#11101) because a
  holding receipt was answered before any picking.
- When a run without the option sees a change that would pick an ignored test in a run with it (rules 6.4 to 6.6),
  its stored result stops answering. An uncertain reach counts as it does for picking: it counts unless rule 6.6
  spares the test. Core asked (#11257), after Kong found that an uncertain reach left the old pass answering.

## Why

- **Opt-in keeps every other proof as it was.** An author marks a test ignored because it needs something an ordinary
  run lacks. Counting it in receipts would make every receipt partial, or every run reach that service.
- **Picked when it has no result.** Rule 6.7 leaves alone a test with no result because the code shipped under
  earlier runs of it. An ignored test was never run unasked, so nothing vouches for the code under it.
- **A failure is an error.** Jin cannot tell a failing live service from failing code. Stored as a failure of the
  code, it would stand until the code changed: rule 4.18 never runs the same code and the same failure again, and
  `forget` never clears a plain failure (rule 9.27). Stored as an error, it is reported and exits as any error, and
  `forget` clears it. The runners already store a test that was skipped when run as an error, because it proves
  nothing.
- **A receipt cannot vouch for what it does not count.** A receipt is written without its ignored tests, so a
  matching one says nothing about them. Answering from it would skip exactly the on-demand run moot asked for, and
  would hide an ignored test's stored error, which removes no receipt.
- **The change is caught when it is seen.** Rule 4.15 keeps no list of what each result covers, so whether an ignored
  test's result is stale can only be told from the changed files of the run that sees the change. A run without the
  option sees it, writes a receipt on the new code, and never runs the test. If the result kept answering, the next run
  with the option would find a matching receipt and an old pass, and trust code no run of the test has seen. So
  what stops the result answering is exactly what would have picked the test in that later run: rules 6.4 to 6.6,
  uncertain edges included. Where rule 6.6 trusts a pass for any test, it trusts this one too.
- **No run by test name.** Jin decides what runs (rule 1.3). The narrowest scope a caller names stays one zone
  (rule 5.6).

## What it costs

- A real fault in the code that only an ignored test catches shows as an error, not a failure, and `forget` can clear
  it. The test's output is in the report either way.
- A pass holds until the change reaches the test. A change in the live service alone does not run it again: Jin
  hashes code, not services (rule 4.16).
- The 30-second limit per test (rule 10.6) applies. A live test that runs longer ends as its error each time.
