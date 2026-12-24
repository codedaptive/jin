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

# Stopping watched runs

Every watched run checks for a stop from `request_stop`. A program that exits during `STOP_GRACE`
(2 seconds from the first request) keeps its exit. After that grace, or immediately on a second request,
Jin ends each remaining run and every process it started and returns `Outcome::Told`. `note_run_end`
counts each watched run ending after the first request once in `runs_ended`. A run requested after a stop
returns `Outcome::Told` without launching anything or increasing the count. The tests are
`stop_requested_logged_tree`, `stop_requested_logged_finished`, `stop_requested_logged_second`,
`stop_requested_logged_late`, `stop_trace::traced_run_obeys_stop` and `stop_due_at_tests`.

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
