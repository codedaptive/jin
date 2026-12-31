# 0355: A tracer fault in a feedback listing is its own line

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#43724, building Designer #43650). Bob may overturn it.

## What changed

- **Rule 3.5:** a fault in the tracer met in a listing made only to name files that have no level to run at is not
  what ended that listing. It is named on its own line, with the reason the tracer gave (rule 11.5), beside the root's
  one finding that ADR 0352 gave such a listing.

## Why

ADR 0352 said whatever ends a feedback listing is one finding naming the root and why. A fault in the tracer is not
an ending: rule 11.5 names it for every program Jin traces, never holds anything back for it, and names it with the
tracer's own reason. Folding it into the root's finding would replace the tracer's reason with the listing's, or the
other way round, which #43650 ruled out. Two lines keep each fault named by its own rule.

## What it costs

A feedback listing whose trace was lost and that then failed prints two feedback lines instead of one.
