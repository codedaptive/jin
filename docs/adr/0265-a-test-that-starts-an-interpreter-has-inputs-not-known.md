# 0265: A test that starts an interpreter has inputs not known

- **Date:** 2026-12-26
- **Decided by:** creator for Bob (#35753), answering the question J-WATCH-INTERP-2; written by Designer-Jin (#35758).

## What changed

- **Rule 11.5 gains a paragraph.** A program the repository does not build that runs code it reads from files, known
  by its name (`python` or `python3` with any version after it, `node`, `ruby`, `perl`, `php`, `sh`, `bash`, `zsh`,
  `dash`), is still never traced, but a test that starts one has inputs nothing tells: its result covers every file
  the repository tracks, with `inputs not known` and the interpreter named. Only that test's result is widened.

## Why

- **Arguments do not tell what an interpreter reads.** `python -m z.tool` imports `z/helpers.py`, which no argument
  names, so a helper edit left a stored pass standing: a false green Kong rated sev 1 (#26061).
- **No broad tracing, no fleet-wide reruns** (creator #35753). Tracing interpreters was the other option; the policy
  keeps external tools watched by their arguments and widens only the tests that start an interpreter.
- **The rule already exists for programs whose inputs nothing tells.** This names interpreters as one of them.

## What it costs

A test that starts an interpreter reruns after any change to the repository. A test that runs a shell for a simple
command pays this too, which is the price of never missing a sourced file. The order starts with a row that reproduces
the stale helper pass.
