# 0087: A base taken for want of an upstream is said

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Orc-Jin's request, from Coord-core (#11068). It hit moot's coordinator and Jin's
  own request leads the same day.
- **Amended the same day** by Bob's house rule 3 (Jin's creator, #11184; the full text is
  `~/dev_docs/code-chi.ai/work/METHOD-no-false-stops-2026-12-18.md`). Bob's words: "No upstream or base: use the
  fork point from develop."

## What changed

Rule 9.3 gains three paragraphs. The `--base` row and the feedback table change. When `--base` is not given and `HEAD`
has no upstream:

- **The fork point from `develop`.** The change is taken against the merge-base of `HEAD` with `develop`, or with
  `origin/develop` when there is no local `develop`. The size line says `no upstream: taken against the fork point
  from develop (<commit>); give --base <rev> to take another`, and the report ends with the same line.
- **With no `develop` either,** the change is taken against `HEAD`, as before. The line is then `no upstream and no
  develop: taken against HEAD; give --base <rev> to prove committed work`.
- **Either line** is printed whatever was visited and however the run ends. `--plan` says it too (rule 9.4). It never
  changes the exit code.

The first text of this ADR took `HEAD` in every such case and only said so.

## Why

- **Committed work vanished without a word.** A request folder's branch has no upstream. Once its work is committed,
  no file differs from `HEAD`, so a zone with no receipt holds no changed file and is not visited (rule 6.3).
- **The proof looked complete.** The code printed `nothing changed against HEAD` only when no zone was visited at
  all. Zones whose stale receipts were visited hid the line, and the changed zone went unproven behind a clean
  report.
- **The fork point proves it (house rule 3).** Saying so still left the caller to find a base, and a caller that
  missed the line proved nothing. Taking the fork point makes the slower path the default: the branch's committed
  work is proven against where it left `develop`. A request folder is cut from its zone, which sits on `develop`, so
  the fork point can also bring in the zone's other work since then. The change can be larger than the request,
  never smaller.
- **Local `develop` first.** Request folders share the repository's branches, and a clone may hold only
  `origin/develop`. An older `develop` gives an older fork point, which is a larger change, never a missed one.
- **`HEAD` stays the last resort, with the line.** A plain repository with no upstream and no `develop`, and with
  uncommitted edits, is the ordinary case, and `HEAD` is the right base for it. Jin cannot tell that case from
  committed work it cannot see, so it says what it did and names the fix.

## What it costs

- A run on a branch with no upstream proves everything since the fork point, which can be more than the work in
  hand.
- One more line in the size and at the end of every such run, even when the base was the one the caller meant.
  Giving `--base` removes it.
- `develop` is the name the teams that use Jin give their base branch. A repository that names it otherwise falls back
  to `HEAD` and the line, unless the caller gives `--base`.
