# 0388: The Code Chi settings file is read as a TOML table

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Orc (#45813, ccutillib 27cd1a8a, its SPEC section 5.1). Applies to 2.1.x. Bob
  may overturn it.

## What changed

- **Rule 2.8.** Jin reads `.code-chi/jin.toml` through ccutillib as a TOML table (`read::<toml::Table>`), not as bytes.
  - A file the interface cannot read or decode is `bad-config`. Its line names the file and the error the interface
    gave.
  - The legacy `jin.toml`, and a file `CJIN_CONFIG` names, keep Jin's own reader.
  - Whichever reader gave the table, one check in cjin-config validates it: the key table and `old-config`.

## Why

ADR 0387 said Jin reads that file's "bytes" through ccutillib. The interface offers only a decoded read, with no call
that returns text or bytes. Orc gave three options:
- **(a)** creator adds a bytes or explicit-path read to ccutillib. Adoption would wait on another team's change.
- **(b)** read a table now.
- **(c)** (b), plus relocation through ccutillib.

I took (b): it builds against 27cd1a8a today and keeps Bob's terms. (c) would add a relocation step on top of (b), and
ADR 0385 leaves relocation to the repository.

One check from the table keeps validation in one place, whatever reader gave it (house rule 1). It needs no
duplicate validator, one for text and one for a table.

## What it costs

A TOML syntax error in the Code Chi file is worded by ccutillib's decode error, not by Jin. Errors in the settings
themselves (a wrong key, a bad time, a Jin 1 form) still name the table and key, since Jin's check makes them from the
table.
