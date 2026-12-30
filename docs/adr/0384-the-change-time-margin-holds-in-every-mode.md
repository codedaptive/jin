# 0384: The change-time margin holds in every mode

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, on Kong's review note to ADR 0377 (#45767, Orc #45768). Applies to 2.1.x. This is a
  placement fix, and nothing about what Jin does changes. Bob may overturn it.

## What changed

- **Rule 12.2.** The paragraph that dates a change against the run's start now opens by saying it holds in every
  mode, and that the look at the end of each run uses the same dating. Its sentence on a report of a write names the
  modes that report writes: `watch = true` and `"files"`.

## Why

ADR 0377 put the table-mode paragraph just before this one. It then read as if the change-time margin applied only to
the table modes. The margin dates reports in both modes that report writes, and the end look dates by it in every
mode. That was already true, and the text now says so where it stands.

## What it costs

Nothing.
