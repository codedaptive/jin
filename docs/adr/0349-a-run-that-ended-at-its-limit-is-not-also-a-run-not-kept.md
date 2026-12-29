# 0349: A run that ended at its limit is not also a run not kept

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#43295, Kong's finding on runners' timeout-wins). Bob may overturn
  it.

## What changed

- **Rule 10.10:** a run or listing that ended at its own limit is never also a run not kept (rule 12.2). A change the
  look at its end finds is not named for it, since its limit's fault already says how it ended and keeps nothing.

## Why

Rule 10.10 says the first end reached decides how a run ended and a later one adds nothing for it. The look for
changed files runs after a run ends; for one cut at its own limit it can only come later. 12.2's line says a run was
not kept because a file changed and asks for a repeat (exit 5). For a run its limit ended, that is not why it was not
kept, and a repeat with the same limit meets the same end. Naming the file there would print a second ending for one
run and point the reader at the wrong cause. The next call lists afresh anyway, so the change costs nothing unsaid.

## What it costs

A file that changed while a listing ran past its limit is not named in that call.
