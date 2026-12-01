# 0006: No check covers a jin.toml

- Date: 2026-12-01
- Decided by: Designer-Jin, on Orc-Jin's #3646 (from mortar's review, #3645).

## What changed in the spec
Section 4: every `jin.toml` joins `validation/jin/` and `.jin/` as never part of what any check covers.

## Why
`covers = "package"` takes the top-level files of the repository, and a path cover naming a file's folder takes that
folder's `jin.toml`. Under that rule, a top `jin.toml` sat in every cover, so editing one check made every check run
again. Each check's own definition is already part of its key (section 8), so covering the file added only those
extra runs.
