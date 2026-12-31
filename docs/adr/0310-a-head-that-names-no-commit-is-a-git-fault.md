# 0310: A HEAD that names no commit is a git fault

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41593, Kong on base-once, cli #41591). Bob may overturn it.

## What changed

- **Rule 12.1:** a `HEAD` that names an object that is no commit, such as a tree, joins a `HEAD` that names an object
  git does not hold: its history cannot be read, and opening the repository ends as the tool fault `git`.

## Why

Rule 12.1 told a repository with no commit yet (a `HEAD` on a branch that does not exist yet, the tool fault
`no-commit`) from a `HEAD` naming a missing object (`git`), but named no `HEAD` that resolves to an object of the wrong
kind. That case has no first commit to find either, and the first commit would not fix it, so it is `git`, not
`no-commit`. Edges already built it so (`roots_error.rs:8`, "HEAD's history cannot be read").

## What it costs

Nothing: the text now says what edges built.
