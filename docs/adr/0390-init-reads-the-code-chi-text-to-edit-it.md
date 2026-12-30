# 0390: init reads the Code Chi file's text to edit it

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Orc (#45849, from cli #45848; ccutillib 27cd1a8a config_file/read.rs).
  Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 9.9.** To add to an existing `.code-chi/jin.toml`, `init` reads its text at the path ccutillib names, for
  the edit alone. It writes back only while the text is still what it read. If the text changed in the meantime, it
  changes nothing and says so.
- **Rule 2.8.** The settings Jin acts on still come only from ccutillib's table read. Only `init`'s edit reads that
  file's text.

## Why

ADR 0387 gave `init` a text edit that keeps comments. Editing means reading the text. 2.8 said the Code Chi file is
read only through ccutillib, which returns only a decoded table, so the two rules could not both be met. Orc offered
three options:
- **(1)** read the text for the edit only;
- **(2)** wait for creator to add a text read to ccutillib;
- **(3)** refuse to add to a Code Chi file.

I took (1). It is buildable now and keeps one source of settings. (2) puts `init` behind another team's change. (3)
would make the new place worse than the legacy one.

Writing back only over unchanged text keeps creator's "no overwrite on conflict" for edits as well as creation.

## What it costs

`init` reads the Code Chi file a second time, as text, and only when it adds to it.
