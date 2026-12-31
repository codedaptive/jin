# 0137: A tool that cannot start is `tool-failed`

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12541 (decision start-failure-reason, from runners). This sets aside
  Orc's recommendation, which was to use the tool's own name as the reason word.

## What changed

- **The 13.1 table** gains the reason `tool-failed`. It covers a runner's tool that is installed but cannot start, or
  cannot answer a question Jin asks it before any build or test. Cargo's host triple and its build environment are
  such questions. Starting the doctest listing counts too, when the program cannot be started at all. The output names the tool and the command. The slower path is that command run
  by hand until it answers, then the same command.

## Why

- **A reason word names a kind, never a program.** Callers and the shared fault log (13.5) branch on a fixed set of
  words. A tool's own name as the reason makes that set open-ended, and every caller would then need to know every
  tool. `git` is in the table because git is Jin's own dependency with its own slower path. It is not a pattern for
  other tools.
- **It is not `tool-missing`.** A missing tool is fixed by installing it, and a tool that is installed but fails is
  fixed by repairing it. They have different slower paths, so they get different words.
- **The tool's name is still said.** 13.1 has the output name the cause as a fact before the last line, so the tool
  and the command that failed are named there.
- **Where the failure falls.** A build or a listing that runs and fails is not covered: those are a stop (11.6) or
  their own timeouts. This word covers only a failure before any build or test starts.

## What it costs

One more word in the table and in the fault log's set.
