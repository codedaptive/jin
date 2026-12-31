# 0267: read-regular is the one reader of a path's state

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin (#35569, #35654), recorded on Kong's finding at publish (#35790, Orc #35797). Bob was
  away and may overturn it.

## What changed

- **Section 15 gains 15.10.** The read-regular crate promises every zone that reads a path's state a look (what the
  path is, no bytes, never waiting) and a read (a regular file's bytes, never waiting), with one mapping of errors to
  absent and unreadable as rule 4.25 gives it.
- **ADR 0262's placement is corrected.** ADR 0262 put the helper "in the crate that reads paths for their state",
  which read as `cjin-evaluator`. A second caller, the repository's file states (`cjin-repo-git`), reads paths the
  same way, so the helper is its own leaf crate, `read-regular`, that both use.

## Why

- **Two zones call it,** core's evaluator and the edges lane's repository reader, so it is a promise between zones, and
  section 15 is where those live.
- **Not `cjin-rows`,** the lowest crate both already reach: it is pure, with no file access, and stays so (house
  rules 3 and 4). Not `procio`: it runs programs.
- **One home caught a real gap.** The evaluator's own mapping made every error but a denied permission absent, against
  rule 4.25; the shared mapping fixes it for every caller at once.

## What it costs

A leaf crate with two public functions. The kind checks it replaces (`cjin-rows` special_kind and special_path) go.
