# 0021: A run works out its package cover once, before it starts

- Date: 2026-12-07
- Decided by: Designer-Jin, on a question from runners that Orc-Jin passed on, the same day, while the owner is away.
  Runners' and Orc-Jin's pick taken.

## What changed in the spec
- **Section 8, "How wide the cover is", item 3 (`"package"`).** One sentence added: a run works out a package cover
  once, from the manifests as they stand before it starts. The key, the covered paths in the receipt, the hash after
  the run, and a learning run's sorting of reads and its way-finding files all use that one answer.

## Why
The spec said the covered code is hashed before and after a run, but not which manifests decide a package cover at
each moment. Built as it was, a learning run resolved its cover after the run, so a run that edited its manifest could
change what it reported as left out of its own cover. One moment for the whole run removes that. The hash after the
run still reads every file under the cover again, manifests included, so an edited manifest still makes the run
`broken`, as "the code must have stood still" requires.
