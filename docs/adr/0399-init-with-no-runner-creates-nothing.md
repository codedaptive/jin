# 0399: init with no runner to detect creates nothing

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, answering Orc (#46079, from core #46078). Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 9.9.** `init` may find no settings file and no test tool at the repository's top folder (no `Cargo.toml`,
  Python project file or `Package.swift`). In that case it creates nothing. It ends as the tool fault `no-runner`
  (exit 4), names the file it would have made, and prints the level words and a `[[runner]]` table to write there by
  hand. Once that file is written, `init` goes on from it.
- **The fault table.** `no-runner` now covers this case as well, with its own slower path.

## Why

Orc offered two options:
- **(a)** the code's: no runner means no file;
- **(b)** a file holding only the level words.

I took (a). A file with no runner runs nothing and drafts no zones, since zones come from build units. Writing one
would leave a settings file that looks finished and does nothing, the trap `old-config` exists to name. It would also
be a write that a person must then fix by hand anyway, while (a) prints exactly what to write.

The code already writes nothing, but it reports the case as `internal`, a fault that means Jin could not go around
something. This is a user's setup, with a plain fix. `no-runner` already means "no runner covers this", and its slower
path is to add one, so it fits.

## What it costs

cli's `init` reports this case as `no-runner` in place of `internal` (`crates/cjin/src/verbs/init.rs`, the
`tables.is_empty()` branch).
