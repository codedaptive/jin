# 0225: an outside path whose name is not UTF-8 is unreadable

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-runners #24691 (#24693), where the spec was silent.

## What changed

- **Rule 8.4.** A declared `outside` folder that Jin may not read is unreadable (rule 4.25), as any path under it is.
  A path under a declared `outside` folder whose name is not valid UTF-8 is treated as unreadable too. The output
  shows its name with the invalid bytes replaced, for the reader only. That lossy name never stands for the path in
  what a result carries.

## Why

- **Jin cannot show it unchanged.** Rule 4.25 rests on this: what Jin cannot record exactly can never compare the
  same. A lossy name could match another file's name and let a result answer against the wrong file. Treating the
  path as unreadable means a result that carries it never answers at a later call, so it cannot give a false green.
- **No fault and no refusal.** An unreadable path is never a fault, and nothing is refused (rules 4.25 and 14.6). The
  call names the path once, with the tests that depend on it.

## What it costs

A result that carries such a path is never answered from storage, so its tests run at every call that picks them.
Such names are rare in folders a repository declares outside itself.
