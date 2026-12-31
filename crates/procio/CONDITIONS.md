# Nested tracing on macOS

- A traced program can start another `run_traced`. One injected library writes a separate
  per-process report for every active run, from the outermost to the innermost.
- Spawn and exec keep the active folders even when the caller clears its environment.
  Passing the same environment on adds no duplicate. A new run adds its own folder only
  for its process tree. Other inserted libraries keep their order.
- Each layer gets the process starts, program launches, failed execs and path operations.
  Both runs see a file opened only by the child after exec, with its original read kind.
- The caller's `JIN_TOOLS` wins, including an empty value. If absent, the tracer can
  pass on its own tools. Each run checks its own command settings and the environment
  kept by `CleanRun` to decide whether it asked for tools.
- Every substitution records both the copy and the requested path. A run with tools
  checks whether the copy started. A nested run without tools reports the requested
  program as `Protected` even if the copy started. For a protected `#!` interpreter,
  that name is the script. A traced helper is never blamed for its protected child.
- A missing `.jin-intact` marker, unreadable report or malformed or truncated record
  gives that layer `ReadLost`. Complete records before the damage still count.
- A failed report open, failed or short write, or unlinked open report removes the
  marker. If removal fails, the tracer tries to damage the still-open report, even
  across a fork. A healthy layer continues recording. A missing start leaves the
  program unseen.
- An unresolved path, re-entry during recording or a hook after thread-local teardown
  loses a record for every layer. The hook removes each layer's marker.
- Linux and Windows tracing are unchanged.

With tools enabled, a native hardened executable outside the system folders runs from a copy keyed by the
original's SHA-256. A PATH link, a direct launch and a script interpreter retain the original in the substitution
record. An unsuccessful copy, a missing start or a changed original prevents proof. The tests in
`tests/runtime/` cover Mach-O slices, launch records, conflicting copies and the per-run hash cache.
The cjin JSON tests exercise the complete launch and registration.

# A wait that fails on a started program

A program that started stays started. When the wait on it fails, `failed_wait(stopped, requested, reason, met)`
decides the outcome, the one rule for every watcher (`watch_run`, the Windows job watcher, the Linux traced
watcher and `exit_outcome`'s case with no exit code and no signal). A stop Jin had already sent keeps its own
outcome: `Told`, `Hung` or `OverLimit`. `StopCause::Bound` is the caller saying the invocation's bound was
reached at the failed wait, and gives `Told`. A requested stop gives `Told`. Otherwise the outcome is
`Outcome::CouldNotFinish { reason, met }`, with `met` taken when the wait loop ends. A failed wait never sets
`start_failed` and is never a start fault. `failed_wait` and `StopCause` are public so callers outside procio
use this rule and keep no copy of it.

# Stopping watched runs

Every watched run checks for a stop from `request_stop`. At the first request Jin sends `SIGTERM` to each
run and every process it started (Windows sends nothing then). It kills what is left `STOP_GRACE` (2 seconds)
after the first request, or at once on a second request; the grace never passes a run's own limit. An end
counts by when Jin first sees it. A run Jin first sees ending at or after the first request, before its own
limit, was ended by the stop: it returns `Outcome::Told`, even with an exit status of its own, and counts once
in `runs_ended`. Its descendants keep the rest of the grace. What a run that ended before the request left
running is killed at once. `note_run_end` adds one to `runs_ended` when a stop has been requested. A run requested after a stop
returns `Outcome::Told` without launching anything or increasing the count. `stop_requested_at` returns none
before any `request_stop` in the process, and afterwards the moment of the first one, as a
`std::time::Instant` in the same clock as `cjin_runner::deadline()`. A second request does not change it.
`request_stop` records the time before it counts the request, so `stop_requested_at` is never none once
`stop_requested` holds. `STOP_GRACE` is measured on the stop clock: `CLOCK_MONOTONIC` on every unix, and
on Windows the time since a process-wide `std::time::Instant` base, held in a `OnceLock` and first read in
the console control handler, which Windows runs on a thread of its own. `request_stop` also stores a second
raw reading for `stop_requested_at`, in the clock `std::time::Instant` uses: `CLOCK_UPTIME_RAW` on Apple systems,
`CLOCK_MONOTONIC` on every other unix, and on Windows the same `Instant`-based reading. Both readings are
written before the request is counted. On unix the signal handler touches only atomics and raw
`clock_gettime` readings. `stop_requested_at` converts its reading to an `Instant` when it is called. Whether
system sleep counts toward `STOP_GRACE` follows the stop clock: it counts on Apple systems, it does not on
Linux, where `CLOCK_MONOTONIC` does not advance during suspend, and on Windows it follows `Instant`. The tests are
`stop_requested_logged_tree`, `stop_requested_logged_finished`, `stop_requested_logged_second`,
`stop_requested_logged_late`, `stop_trace::traced_run_obeys_stop`, `stop_due_at_tests`,
`stop_requested_at_from_tests` and `stop_requested_at_records_only_the_first_request`.

# Sealing

`seal_fds` and `seal_fds_with` seal a command before it starts, so a process it leaves running never holds
the caller's descriptors or handles. `run`, `command_for` and cjin-runner's `held_spawn` all seal through
them.

- On Unix, the child closes every file descriptor from 3 up, except the jobserver's that `MAKEFLAGS` or
  `CARGO_MAKEFLAGS` names for it. Where `close_range` is refused, each open descriptor is marked
  close-on-exec instead. The tests are the rows in `tests/seal_fds.rs`:
  `run_seals_caller_fds_from_a_detached_grandchild`, `refused_close_range_still_seals_the_listed_fds` and
  `sealing_keeps_only_child_jobserver_fds`.
- On Windows, the calling process's own standard input, output and error handles are marked not
  inheritable, so no child gets them as stray handles. A child given the caller's stdio on purpose still
  gets its own inheritable copy. The test is `tests/seal_fds_windows.rs`
  `sealed_spawn_keeps_caller_stdout_from_a_detached_grandchild`: a grandchild that outlives the call
  leaves the caller's stdout pipe at end of file while it still runs.
