# 0236: a read error other than "nothing is there" is unreadable

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #25549 (#25566), where the spec was silent.

## What changed

- **Rule 4.25 says when a path is absent.** A path is absent only when the system says nothing can be there:
  - the path is not found;
  - a path above it is not a folder.
- **Every other read error makes the path unreadable.** That includes a link loop, a name too long for the system,
  an input or output error, and any error the rule does not name. An unreadable path never compares the same, as
  4.25 already says.

## Why

- **The old rule did not cover these errors.** It named permission problems, unsearchable folders and special kinds
  of file, and said nothing about other errors. The code read all of them as absent. That is a removal Jin cannot
  show, and a false green when the stored row was absent too.
- **A parent that is not a folder is a fact about the path.** When a path above is a file, nothing can be at the
  path. That is the same as not found, so it compares as absent.
- **The other errors are not.** A file may still be there behind a link loop or a name too long for one call, and
  Jin cannot read it. That is exactly what unreadable means.
- **One list ends the questions.** Naming the two "nothing is there" answers, and making everything else unreadable,
  settles any error not yet met.

## What it costs

- **Some paths now always rerun their tests.** A path behind a lasting link loop or too long a name is unreadable at
  every call, so its tests run fresh each time. That is rare, and it is the safe side.
- **Proven on each OS.** The work depends on how each system reports a missing path (Windows reports a missing folder
  above as not found), so its OS part is proven on macOS, Linux and Windows.
