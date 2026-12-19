# 0175: A seen program with unknown inputs is kept; a missing test program is build-output-missing

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #13111 (tracer-faults-keep; `harness.rs:96`, `:103`, `file.rs:23`,
  CONDITIONS.md:16). It takes option (c).

## What changed

- **Rule 11.5's "program whose inputs nothing tells"** now covers a program Jin had seen before, the test's own
  program included. When this build of it has neither a compiler trace nor a dependency file, the result is kept with
  the widest cover and named `inputs not known`, as for a program Jin had not seen.
- **A new reason word, `build-output-missing`.** It covers a build that ended well but left no test program where
  its tool said it built one. It is a tool fault (exit 4) for that root; the other roots go on, and the slower path is
  the same command.

## Why

- **What an earlier build was built from says nothing about this one.** That rebuild happened because something
  changed. The stored reads describe the program before that change. The case is 11.5's, not a reason to hold
  the test, and 14.6 removed holds. "Had not seen before" in 11.5 described the first case found, not a limit.
- **A missing test program is not a hold.** There is nothing to run, so there is no result to keep or hold. It is
  not the code's failure either: the build ended well, so it is not house rule 3's failing build. Jin could not do
  its work, so it is a tool fault, and the same command builds again. That is the shape of `build-timeout`: one root
  out, the rest going on.
- **Why a new word.** `tool-failed` is for a tool that cannot start or answer before any build. This tool built and
  answered, and then its output was not there. Reason words name kinds (13.1).

## What it costs

- A test whose program lost its dependency file reruns on any change to the repository, until a build Jin sees
  tells its inputs again.
