# 0015: The scrub takes each value out whole

- Date: 2026-12-02, with the overlap rule settled on 2026-12-03
- Decided by: Designer-Jin, on three questions from Coord-receipts, the first a sev 1 from the spec-guard check
  inside a receipts request's review. The scrub rules are the owner's (2026-11-21): no host name, and the person's values
  taken out whatever their length. This change says how the values come out of text that also holds paths.

## What changed in the spec
- **Section 7, "A shared receipt is scrubbed".**
  - Each value, and the host name, comes out whole, including any space inside it. Cutting a path at a space never
    leaves part of one behind.
  - Where values overlap in the text, the whole stretch they cover comes out as one. A stretch that holds the whole
    host name is marked as the host.
  - A person's value or a host name shorter than 8 characters is taken out where it stands as a word of its own, and
    is left alone inside a longer word.

## Why
The scrub cut each absolute path at the first space before it took values out. A Windows profile folder such as
`C:\Users\John Smith` came out as the path marker followed by `Smith`, and a macOS `HOME` with a space did the same.
Matching every value whole, on the text as written, closes that leak for every value, not only the home folders.

Once values went first, `USER=bob` turned the host `bob-mbp` into the env marker followed by `-mbp`. The first wording
(2026-12-02) said the longer value goes first. That handles one value inside another, but not two that only partly
overlap: whichever goes first, the other's tail shows. Taking out the whole stretch they cover handles both cases, and
`bob-mbp` still goes as the host.

Taking a value as short as `al` out of every word would wreck the text and still say nothing about the person. As a
word of its own it is taken out, so the name never shows.
