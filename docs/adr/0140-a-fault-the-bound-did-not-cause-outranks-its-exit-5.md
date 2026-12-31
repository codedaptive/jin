# 0140: A fault the bound did not cause outranks its exit 5

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12619 (decision bound-cut-fault, from cli signals #12606). It takes
  Orc's pick, (a), and adds the converse.

## What changed

- **Rule 10.3** gains a paragraph about faults under the bound.
  - What the bound stopped is never a fault. A listing, a build or a call to Ting or git that the bound ended, or that
    ended at a deadline the bound cut short, counts as work left, as 10.10 counts what a stop ended.
  - A tool fault the bound did not cause still outranks exit 5 (9.1), whether it came before the bound passed or after.

## Why

- **Exit 5 promises that repeating finishes the work (ADR 0123).** A tool that is not installed, or a git call that
  failed on its own, would fail again on the repeat. So exit 5 would send the caller round the same command for ever,
  and exit 4, which names the fault and its slower path, is the true answer. 9.1 and 13.1 already rank 4 above 5.
  When the fault came does not change what it is.
- **The bound's own stops are not faults.** 10.13 cuts each deadline to the time the bound leaves, so a build ended
  there could be read as `build-timeout`. It is not one: the bound caused it, and the repeat gets the time it needs.
  That is the same line ADR 0128 draws for a stop signal.

## What it costs

None. Jin only has to know whether the bound caused a given end, and it does: it set that deadline itself.
