# 0392: init's re-read before replacing is best effort

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Orc (#45910, from cli #45901). Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 9.9.** Just before it replaces an existing `.code-chi/jin.toml`, `init` reads the text again.
  - If the text differs from what it first read, it changes nothing and says so.
  - The SPEC now says plainly that this check is best effort: a write landing between that last read and the replace
    is not caught.
  - `init` takes no lock.

## Why

ADR 0390 promised a write-back "only while the text is unchanged". No file system offers a replace that depends on
the old bytes: an exclusive rename checks only that the target is absent, and a swap is unconditional.

Orc gave three options:
- **(1)** best effort, stated;
- **(2)** add an advisory lock, which binds only editors that also take it, and nothing else in the fleet does;
- **(3)** refuse to edit, which would make the new place worse than the legacy one.

I took (1). `init` is a command a person runs, so the window is milliseconds, and the SPEC now states the guarantee
Jin can actually give.

## What it costs

A hand edit made at the same moment as `init` can rarely be lost.
