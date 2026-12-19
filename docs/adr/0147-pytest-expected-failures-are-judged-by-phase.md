# 0147: pytest's expected failures are judged by phase

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12721 item 2 (runners #12708). It amends one of runners' readings and
  confirms the other.

## What changed

- **Rule 4.23's bullet on expected failures** gains two lines for pytest.
  - The phase that reported the expected failure decides, never its message text:
    - setup means the body never ran, so it is a skip (`run=False`, or `pytest.xfail` in a fixture);
    - call is the expected failure;
    - teardown belongs to the same expected failure.
  - Phases that agree give one verdict, and the test is counted once.

## Why

- **The skip edge was right for the wrong reason.** Runners read an expected failure whose text starts `[NOTRUN]` as
  a skip. pytest does write that text for `run=False`, but any author can write it in a reason. The fact that matters
  is that the body never ran, and the setup phase says that. Reason words name kinds, and a verdict never reads a
  message.
- **The teardown edge was wrong.** Under the mark, pytest reports the call as `xfailed`, and a teardown error as
  `xfailed` too. Runners read the two reports as no single verdict, which is an error.
  - 4.23 says the test is judged as the tool judges it, and the tool judged it as one expected failure.
  - An error here would stop work (exit 1) on a test the tool calls fine. That is a false stop, which house rule 3
    forbids.
- **Counting each phase as a test would break 4.23's count,** which counts tests, not reports.

## What it costs

- A teardown that pytest folds into the expected failure is not reported to the user as an error, because pytest does
  not report it as one either.
