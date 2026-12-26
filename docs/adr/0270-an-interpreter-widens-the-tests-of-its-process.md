# 0270: An interpreter widens the tests of its process

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on runners' question through Orc (#36083). Bob was away and may overturn it.

## What changed

- **Rule 11.5:** a test that starts an interpreter the repository does not build widens the results of every test
  that ran in the same process, each named, never a test of another launch. A file listed in `[feedback] per_case`
  runs each test alone, so only the one test is widened, and the line naming the interpreter points to that setting.

## Why

- **One process, one trace.** The tests of a file run in one process (10.4), and the trace cannot tell which of them
  started the interpreter. Widening one guessed test could leave the real one answering from a result that misses
  what the interpreter read.
- **Splitting to find the test costs reruns Jin cannot bound.** Running each test alone at every call, or a learning
  run that must then keep that test alone, adds launches and a new kept state. `per_case` already gives a repository
  that wants it the exact answer, by its own choice.

## What it costs

Every test of such a file goes stale at any change to a tracked file until the file is listed in `per_case`.
