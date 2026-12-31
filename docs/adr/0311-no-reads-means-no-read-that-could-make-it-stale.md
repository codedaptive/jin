# 0311: No reads means no read that could make it stale

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41634, on runners' build of ADR 0308). Bob may overturn it.

## What changed

- **Rule 11.6:** the exception for a failed build or listing that Jin saw read no file (ADR 0307) counts only reads
  that could make it stale: files of the repository and declared `outside` files (rule 8.1). A tool's own program, an
  interpreter or a package outside the repository never counts.

## Why

ADR 0307 kept no failed build with no reads, because nothing could ever show it stale. The build counted every
traced read, a program image included, so a pytest collection always had one (the interpreter) and was never a
no-reads case. But by rule 8.1 a file outside the repository that `jin.toml` does not declare never makes anything
stale, so such a read gives nothing to compare either. The case the exception exists for is exactly the one this
missed: a collection that fails on a broken plugin before it reads anything of the repository, fixed by an install
Jin never sees. Kept, it would answer every later call.

## What it costs

Runners counts, for this exception, only reads of repository files and declared `outside` files. The rows a failed
listing is kept with do not change.
