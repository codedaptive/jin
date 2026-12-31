# 0337: A doc test gives its file a role, and show gives the listing answer

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-cli (#43012). Bob may overturn it.
- **Replaces:** ADR 0329's paragraph that the runner need not place doc tests for roles, and ADR 0335's line that
  `show` gives the newest listing's ending as stored.

## What changed

- **Rule 15.11:** a doc test is placed in the source file it is written in, so it gives that file its role like any
  other test: a product file that holds tests, or a test file where the listing also places a test of the other kind
  there (rule 3.4).
- **Rule 9.28:** of listings, `show` prints, for each root `jin.toml` configures, the listing answer rule 11.6 gives
  now: a kept failed listing that answers, before any listing that ended well. A root no longer in `jin.toml` is not
  shown.
- **Rule 15.15:** the program reads that answer through core for `show`; `tests-for` still reads the newest note's
  roles as stored.

## Why

0329 rested on the cargo runner placing no doc test in a file. It does: it stores a doc test's file from the path
rustdoc names (`stored_file.rs`), and `tests-for` gives tests by their stored file. So doc tests do reach `tests-for`,
and with no role their file's doc tests were left out as not known, against 9.26, which gives a test written in
product code at the lowest level. The role is what 3.4 already says; the runner writes it from the placement it
makes. Filtering doc tests out of `tests-for` instead would hide tests that do cover the file.

`show` is read to see why a root fails. Rule 11.6 lets a kept failed listing answer before a newer listing that ended
well on the same state (ADR 0321), so the newest note can be a clean one while the failure is what `prove` answers
with. Showing the newest would hide the answering failure.

## What it costs

`show` checks each configured root's kept listings against the folder, as `prove` does, before printing them.
