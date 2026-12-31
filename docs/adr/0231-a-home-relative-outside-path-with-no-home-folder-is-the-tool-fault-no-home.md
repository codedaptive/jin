# 0231: a `~/` outside path with no home folder is the tool fault `no-home`

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #25104 (#25105). The spec was silent, and cli needs a reason
  word.

## What changed

- **Rule 8.4.** A declared `outside` path starting `~/` names a path under the home folder Jin was started with. When
  Jin was started with no home folder, the path cannot be resolved: `HOME` is unset, empty, or not an absolute path.
  A verb that needs the declared `outside` paths then ends as the tool fault `no-home` (exit 4), naming the entry.
- **Rule 13.1.** A new row, `no-home`. Its slower path: `HOME` set to your home folder, or the path written as an
  absolute path, then the same command.
- **Rule 15.2, wording only.** The rows source promises to the runners and the procedure:
  - one shared walk per call, until a build;
  - a fresh look that never replaces that walk;
  - dropping the walk after a build;
  - a bound past which no walk runs, where a walk cut short gives no listing;
  - a failure, naming the entry, for a declaration it cannot resolve.

## Why

- **Jin never guesses a home folder.** It could take one from the system's user records, but the caller may have
  unset `HOME` on purpose, as a sandbox does. A wrong home folder would make Jin hash the wrong file's bytes, and a
  result could then hold while what the test read had changed.
- **It is not `bad-config`.** The `jin.toml` is fine; what is missing is in the environment Jin was started with, so
  the slower path is different.
- **Rule 15.2** writes down what the runners rely on from the rows source, as ADR 0064 asks. Names and signatures stay
  Ting's to show.

## What it costs

A caller who starts Jin with `HOME` unset and declares a `~/` outside path gets exit 4 until it sets `HOME` or writes
the path absolute.
