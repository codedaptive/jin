# 0411: A path kept in its plain form may be opened in it

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, on Kong's question on held-B3 (#46848, Orc #46852), after the evaluator's top was
  stored in its plain form (#46799). Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 15.8, opening a path in its plain form.** A zone that keeps a path in its plain form may also open it in
  that form. A part ending in a dot or a space is the exception: such a path is opened in the form it was given.

## Why

Rule 15.8 said which form a path is compared in and nothing about which form it is opened in. Storing the evaluator's
top in its plain form made the same value reach file access (`path_state`, `read_dir`, `exists_as`), so the gap
became a question. On Windows the system's file calls add the verbatim prefix themselves to an absolute path past the
old length limit, so the plain form opens the file the verbatim one names, and one stored form serves both.

Windows trims a final dot or space from a part of a path with no prefix, so for such a part the plain form names
another file. The plain form of a path with no prefix is that path unchanged, so the exception reaches only a path
that came in verbatim. No caller hands the evaluator such a top (core #46795).

## What it costs

Nothing in the code: no zone holds a second form for opening.
