# 0398: A missing `CJIN_CONFIG` file is `bad-config`

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#46053, point 1). It also writes down Coord-cli's readings from
  #46051. Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 2.8, `CJIN_CONFIG`.**
  - A verb other than `init` whose named file is missing ends as `bad-config`, and the line names the file as
    missing.
  - `init` creates the named file only in a folder that already exists. It makes no folder for it.
  - Every line names the file as the variable gave it.

## Why

Core read a missing named file as `bad-config`; cli read it as no settings. The variable names the one file Jin reads
in place of both places, and Jin then looks at neither place. So a missing file can't fall back to a place, and it
can't fall back to no settings either: Jin never puts a default in place of what it was asked to read (rule 2.8's
`bad-config`). A test or a tool that names a file and gets silent defaults would be testing something other than what
it asked for.

The other two points are cli's readings, written down so the next builder finds them in the SPEC:
- `init` making `.code-chi` is promised only for the Code Chi place.
- The standard places are named under the top folder, but this file is named the way the caller wrote it.

## What it costs

cli's `read_settings.rs` changes, from no settings to `bad-config`.
