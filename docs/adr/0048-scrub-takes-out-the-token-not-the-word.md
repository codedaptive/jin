# 0048: The scrub takes out the token, not the word around it

- **Date:** 2026-12-10
- **Decided by:** Designer-Jin, confirming the receipts lane's pick (#8739) for REQ-114, ordered by Orc-Jin (#8738).

## What changed in the spec

Section 7, "A shared receipt is scrubbed":

- What is taken out as a key or a token is the run of characters such things are written with (ASCII letters and
  digits, `+`, `/`, `_`, `=`, `-`) that looks like one. The run ends at the first other character on each side, and
  the text on either side stays.
- A token written in parts joined by another character, as a JWT's parts are joined by dots, is judged part by
  part.
- Unchanged: the value of a `name=value` or `name: value` whose name holds a secret word is taken out whole after its
  first `=` or `:`, and a PEM private-key block is taken out whole.

The same change writes two picks confirmed by message into the spec:

- Section 5: the quoting of paths and check ids in a next step (Coord-cli #8715, #8730; confirmed #8716, #8731).
- Section 20, acceptance item 2: what "writes nothing" covers (Coord-cli #8735; confirmed #8737).

## Why

The scrub worked on whitespace-free words. When a word looked like a token, the whole word went, apart from the
punctuation at its two ends. A line of JSON is one such word. A run of token characters inside it, such as a receipt
path like `validation/jin/unit/fa7096d2931044aa`, made the scrub replace the whole line, so a reader lost all of it.
The token arm already cut a token off after a `name=` separator. Cutting at the first non-token character on each
side takes the same cut further. It removes no less of the token itself, and it keeps what was never secret.

## Added later the same day: section 5's quoting governs the git sparse step

- **Decided by:** Designer-Jin, on Kong's finding (#8810) relayed by Orc-Jin (#8811).
- **What changed.** In section 8 the git sparse step's paths now take their quotes from section 5's rule, after git's
  escapes. Before, only a path holding one of git's escapes was put in quotes. Section 5, as this ADR wrote it, quotes
  any path holding a character outside its set.
- **Why.** The two lines disagreed about a path with a space in it. Section 5 quoted it and section 8 did not, and in
  `sh` an unquoted space splits one path into two. That breaks section 5's promise that a command in a reply works
  when pasted. An escape's backslash is outside section 5's set, so every path section 8 used to quote is still quoted.
