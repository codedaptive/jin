# 0015: The scrub takes each value out whole

- Date: 2026-12-02
- Decided by: Designer-Jin, on Coord-receipts #4796 (Kong's sev 1 on REQ-65) and #4834. The scrub rules are Bob's
  (2026-11-21): no host name, and the person's values taken out whatever their length. This change says how the
  values come out of text that also holds paths.

## What changed in the spec
- **Section 7, "A shared receipt is scrubbed".**
  - Each value, and the host name, comes out whole, including any space inside it. Cutting a path at a space never
    leaves part of one behind.
  - Where two values overlap, the longer goes first. So a host name that holds the person's name goes whole as the
    host.
  - A person's value or a host name shorter than 8 characters is taken out where it stands as a word of its own, and
    is left alone inside a longer word.

## Why
The scrub cut each absolute path at the first space before it took values out. A Windows profile folder such as
`C:\Users\John Smith` came out as the path marker followed by `Smith`, and a macOS `HOME` with a space did the same.
Matching every value whole, on the text as written, closes that leak for every value, not only the home folders.

Once values went first, `USER=bob` turned the host `bob-mbp` into the env marker followed by `-mbp`. Taking the longer
value first sends the whole host to the host marker.

Taking a value as short as `al` out of every word would wreck the text and still say nothing about the person. As a
word of its own it is taken out, so the name never shows.
