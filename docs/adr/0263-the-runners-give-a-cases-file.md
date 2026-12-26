# 0263: The runners give a case's file, in one form

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on Orc's decision request runner-case-name-interface (#35584, runners #35581, a sev 2
  boundary finding). Bob was away and may overturn it.

## What changed

- **Section 15 gains 15.9.** The runners promise the procedure and the program a case's file: in rule 8.4's one form,
  a target-placed test as its target's folder with a trailing `/`, and every zone that names or matches a case's file
  takes it from them.

## Why

- **Core and the program now call it.** A surface another zone calls is a promise, and section 15 is where promises
  live; the name and signature stay Ting's to show from the code (ADR 0064).
- **One form or two names for one file.** Row-name-escape writes every stored name in rule 8.4's form. A zone that
  built a case's file its own way could write it differently and fail to match the result that carries it.
- **The trailing `/` is meaning, not decoration.** It is how a target-placed test (rule 7.5) is told from a file of
  the same name, and callers already test for it.

## What it costs

Nothing new: the runners lane has written the function; this records what it promises.
