# 0386: The settings file is found and read through ccutillib

- **Date:** 2026-12-29
- **Decided by:** Bob through creator required ccutillib's config-file interface (#45777). Director-Jin (#45803)
  pointed out that ADR 0385's "may" left room for a locator of Jin's own (Orc #45799). Applies to 2.1.x.

## What changed

- **Rule 2.8.** Jin finds its settings file in the two places, and reads its bytes, only through ccutillib's
  config-file interface. It has no locator or reader of its own beside it. It never asks that interface to move,
  write or merge the file.
- **Unchanged:** the defaults, the key table, `bad-config`, `old-config` and every check stay Jin's, in cjin-config.

## Why

ADR 0385 said ccutillib "may" locate the file, and the SPEC did not name it at all. Orc read that, fairly, as leave
to build a locator in Jin. Creator's brief requires the shared interface. A second locator in Jin would duplicate the
lowest library that covers it, which house rule 1 forbids.

The exact calls are not settled here: the API reference was asked for in #45795. The SPEC names the interface, not its
signatures. The lanes read the API from ccutillib itself.

## What it costs

Jin depends on ccutillib for reading its settings, through the interface only (house rule 2).
