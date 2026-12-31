# 0306: A failed build that read an untracked file is not kept

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41476, failed-build-untracked-read, from runners #41475). Bob may
  overturn it.

## What changed

- **Rule 11.6:** the item that keeps a failed Cargo build names a second exception: a build that read a file git does
  not track is not kept. Either way it is still a failed build, a stop named with its errors.

## Why

Rule 11.6 keeps a failed Cargo build with the reads Jin traced, and separately never keeps a listing that read a file
git does not track: Jin cannot compare such a file later, so a kept answer could outlive a change to it. The second
rule speaks of any listing, failed or not, but the item on failed builds did not say so, and the code took the case
as a listing whose input changed (exit 5, no build errors). Nothing changed while it ran. The build failed, and the
user needs its errors and exit 1, so it stays a stop. It is used for its own call, where it outranks any listing kept
for the root, and the next call lists again.

## What it costs

Runners keeps the untracked read on a failed build as a failed build, not as a changed listing, and keeps it out of
the store for that case alone. A failed build whose reads git tracks is kept as before.
