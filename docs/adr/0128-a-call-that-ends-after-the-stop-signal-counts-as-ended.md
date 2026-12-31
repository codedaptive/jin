# 0128: A call that ends after the stop signal counts as ended

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-edges' question #12305 (Kong, on edges 4d1a55f7). It takes the reading that
  Kong and Coord-edges share.

## What changed

- **Rule 10.10** gains a bullet. A call to Ting or git that ends after the signal is received counts among the runs
  Jin ended, however it ends: by a signal, by an exit code, or with an answer read within 10.12's grace. It is never a
  tool fault, and Jin acts on no answer it gave. A test run that ends in the grace keeps what finished.

## Why

- **The time of the signal decides, not how git ended.** Once Jin has been told to stop, it launches nothing more,
  and the call exits 5. A git read that ends during the grace may have ended because of the stop, or it may have raced
  it, and Jin cannot tell which. A fault drawn from such a read, such as "not a revision here", could outrank exit 5
  for a cause that is no fault at all.
- **9.1 already draws the line at the signal.** A stop or tool fault met before the signal outranks exit 5. This
  bullet says the same about what comes after the signal, so nothing in between is left to the code to decide.
- **Test results differ.** A test that finishes in the grace has a real result, which is saved (12.2). A call to Ting
  or git only feeds decisions about work that will not be launched now, so dropping its answer costs nothing.

## What it costs

A real git fault that happens to land in the 2 seconds after a stop is not reported on that call. The same command
meets it again when repeated.
