# 0212: A routed compile is the compiler's own

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, putting into the spec the hook cli built in d3c3e8ba (Orc #23285) for the rustc
  routing of ADR 0206.

## What changed

- **Rule 11.10, a new item.** When Cargo starts Jin as its rustc wrapper, Jin only routes the compile. It runs no
  verb and adds nothing to what the compile prints. It exits with the routed program's exit code, which is not one
  of Jin's exits. It has no stop handling of its own: the run that started the build ends it (rule 10.10). A routed
  program Jin cannot start, or one that ends with no exit code, ends the compile with exit 1, which Cargo reports as
  a failed build.

## Why

- **Cargo reads the wrapper as the compiler.** A routed compile has to look to Cargo exactly as the compiler would.
  Its output feeds Cargo's diagnostics and its exit code decides whether the build failed. One line of Jin's own
  output, or one of Jin's exit codes, would corrupt both.
- **One stop protocol per call.** The call that runs the build already ends every process it started (rule 10.10).
  A second protocol inside each routed compile would race with it and could report a stop that the call is
  counting.
- **Exit 1 when there is nothing to pass on.** Cargo treats any non-zero exit as a failed compile, so the build fails
  as rule 11.6 describes. Jin does not invent a meaning for it.

## What it costs

Nothing: cli built this in d3c3e8ba.
