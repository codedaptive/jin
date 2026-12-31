# 0148: Writing the answer has a deadline

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12723 (cli's Tao fix, #12717). It takes Orc's pick and adds the reader
  that closes its end.

## What changed

- **The 10.13 table** gains a row. Writing the answer to standard output has 60 seconds altogether in a call, whatever
  `--within` says.
  - Past it, the call is the tool fault `output-blocked` (exit 4), unless a stop outranks it (9.1).
  - Jin stops writing, and says so once on standard error and in the fault log.
- **A reader that closes its end is no fault.** One example is `cjin prove … | head`. Jin stops writing and exits as
  the call would have.
- **13.1's reason table** gains `output-blocked`. Its slower path is the same command with its output read as it
  comes, or sent to a file. The saved results answer it without running the tests again.

## Why

- **10.13 says every wait has a deadline,** and a blocked write had none. A caller that waits for Jin to exit before
  it reads the pipe deadlocks with Jin once the pipe's buffer fills: that is Tao's case. Without a deadline both sides
  wait forever. That is a false stop in all but name.
- **Why exit 4 and not the verdict.** The caller has not got the answer, its next step included. Exit 0 would tell it
  everything is fine while what it needed never arrived. A tool fault is "something Jin could not go around that says
  nothing about the code", and that is exactly this case.
  - A failing test still outranks it (9.1), because the code's news comes first.
- **Why a closed reader is different.** A reader that closes its end chose to stop reading, and nothing waits. The
  pipeline's own exit code is then the reader's.
- **Why `--within` does not shorten it.** `--within` bounds the work, and the work is done. The 60 seconds can pass the
  caller's bound only when the caller is not reading.
- **The slower path is cheap.** Results are saved as each run ends (12.2), so the repeat answers from the store.

## What it costs

- A caller that reads slowly, more than 60 seconds for the whole answer, gets exit 4 and must repeat the call.
