# 0064: Each zone's promises are a section of the spec

- **Date:** 2026-12-11
- **Decided by:** the owner, through creator #9696: one written document per repository; a zone's interface promises (what a
  call guarantees, refuses, and what other zones may rely on) are sections of its spec, there are no hand-written
  INTERFACE files, and the public surface (names and signatures) is generated from the code by Ting. Merged as orc
  found work on Orc-Jin's order #9698.

## What changed in the spec

- A new section 23, "What each zone promises the others", with one part each for `checks`, `receipts` and `runners`,
  taken from their INTERFACE files. `procio`'s surface stays in section 22, item 5; `cli` is the top and has none.
- `crates/checks/INTERFACE.md`, `crates/receipts/INTERFACE.md` and `crates/runners/INTERFACE.md` are removed.

## Why

The INTERFACE files mixed two things: names and signatures, which Ting now generates from the code, and the promises a
caller builds on, which no tool can read from the code. Only the promises were kept, in the words of the rest of the
spec. The section is placed last so no section number the other documents cite moves.

## What it costs

A caller looking for a function's exact name or parameters asks Ting instead of reading a file.
