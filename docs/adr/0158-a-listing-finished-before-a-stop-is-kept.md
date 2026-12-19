# 0158: A listing finished before a stop is kept

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12833 (decision stop-and-untracked, item 1, from core #12810).

## What changed

- **Rule 10.10** gains a bullet on listings and builds.
  - One that finished before the stop signal is kept by the usual rules (11.6).
  - One that ends after the signal is counted among the runs Jin ended and is not kept, however it ends.

## Why

- **"What finished is saved" already covered a listing finished before the signal.** `cases.rs:64-66` dropped such
  listings, and that throws away work that is whole and whose reads were seen. The rule now names listings, so the
  code keeps them.
- **After the signal, a listing is the same case as a call to Ting or git.** It can end because Jin's signal reached
  it, or in the grace by chance, and Jin cannot tell which. A listing's answer is whole or nothing: unlike a test run,
  it has no finished parts to keep. So it is counted as ended, the next call lists afresh, and that costs one listing.

## What it costs

- A listing that would have finished within the 2-second grace is listed again by the next call.
