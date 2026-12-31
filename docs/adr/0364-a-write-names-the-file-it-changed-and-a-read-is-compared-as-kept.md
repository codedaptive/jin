# 0364: A write names the file it changed, and a read is compared as it is kept

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Coord-runners (#43994, a Kong point on plain-path-crate). Bob may overturn it.

## What changed

- **Rule 15.8, the key form:** a program a run started is a read, so it is kept in the key form too.
- **Rule 15.8, new bullet "Which file, and what is kept":** a question about which file a path reaches takes the
  canonical form: whether a program or a read is a file a build made, and what a write changed. A read is compared
  with those in the key form it is kept in, never resolved again to compare it. So a read of a link's own name is
  never a read of a file the run made (rule 11.8), and the link stays an input as its target text.
- **Rule 15.8, new bullet "A relative path with no known folder":** a traced relative path whose folder the trace does
  not give is never resolved against Jin's folder or any other. It is kept apart, and the run's result is inputs not
  known (rule 11.5).

## Why

15.8 said every read is kept in the key form but not how a read is compared with a write. Resolving a read only for
that comparison judges a different path from the one the row keeps. Take a tracked link the run reads, whose target
the run made: the read would count as one of a file the run made, and the link would drop out of the result's
inputs. A later change to the link would then not make the result stale. Comparing the kept form with the file each
write changed avoids that. The only cost is the other way round, a link the run itself made and then read, which is
read as an untracked file and not kept. That is safe.

A relative path whose folder is unknown names no one file. Resolving it against Jin's own folder could name a wrong
file and narrow the result's cover. Such a trace has missed where the run read, which is the case rule 11.5 already
covers.

## What it costs

The runners keep a missed program in the key form and stop resolving a read again to compare it with writes. Cargo's
output lookup and the written set stay canonical. The unknown-folder read leads to inputs not known where today it
is only kept apart.
