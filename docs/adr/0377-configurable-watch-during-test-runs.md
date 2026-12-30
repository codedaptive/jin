# 0377: Configurable filesystem monitoring during test runs

- **Date:** 2026-12-29
- **Decided by:** Bob, through creator (#45515, creator's `ADR-jin-2.1-watch.md`, accepted 2026-12-29). Designer-Jin
  wrote the SPEC text and made the calls listed under "Calls the SPEC makes". Applies to 2.1.x. ADRs 0375 and 0376
  govern 2.0.x, which stays bug-fix only. No release or fleet rollout is implied.

## Decision (creator's accepted text)

Keep normal execution fast. Let the repository choose how fine change notifications are, which executions use them,
and how long Jin listens for delayed delivery after execution. Monitoring supplements the trace and the end-of-run
checks. Those checks stay active in every mode.

```toml
[watch]
mode = "off"

[watch.prove]
mode = "directories"
settle_ms = 1000
```

- A missing watch setting is off. The 2.0 boolean forms stay: `false` disables monitoring, and `true` keeps the 2.0
  experimental watcher and its closing behaviour. A table configures the new modes.
- Table defaults are `mode = "off"`, `scope = "prove"`, `settle_ms = 1000`. Zero drains reports already queued, with
  no added wait. Unknown modes, an invalid scope and negative or fractional milliseconds are `bad-config`.
- Scope `"prove"` selects proof generation only. Scope `"all"` selects every invocation that runs tests. Neither
  starts a daemon. Planning, read-only queries and invocations that run no tests never watch or wait.
- The base settings are resolved once. For prove, only the supplied `mode` and `settle_ms` from `watch.prove` are
  laid over them. There is no nested scope.
- Off creates no watcher or closing marker and adds no delay. Normal cleanup of stale temporary files stays.
- `"files"` takes path-level changes. On macOS these come from FSEvents file events.
- `"directories"` flags changed folders. On macOS it uses kqueue. Their relevant entries are then compared with the
  baseline by the existing input checks, additions, removals and renames included. It never depends on rebuilding
  one filename per wakeup. A folder signal alone does not invalidate every test.
- Other platforms use equivalent native capabilities.
- A requested watch that is unavailable is reported through `cannot-watch`, never silently turned off.
- Observation starts before the first monitored run and continues while children run.
- After the last run, late reports are collected until one fixed monotonic deadline measured from the end of
  execution. Then queued reports are drained and affected inputs reconciled.
- There is no per-test, per-file or per-worker sleep, and no deadline that resets on each event.
- Settlement is not charged to test durations.
- A detector overflow or loss stays visible. A quiet interval cannot establish that every event arrived.

## Calls the SPEC makes

Creator's text leaves these open. The SPEC settles them as follows.

1. **The two forms are exclusive.** `watch = true` and a `[watch]` table cannot both be set, since TOML refuses it.
   `[watch.prove]` may set only `mode` and `settle_ms`.
2. **Which calls run tests.** Any call that runs no test never watches and never waits, whatever the scope.
3. **No mark and no late line in the table modes.** A report after the deadline is not taken and ends nothing. The
   end look has already judged what lasted.
4. **Lost reports.** When the system says it lost reports, every run those reports covered is not kept, on a line
   of its own (exit 5). That line names no file.
5. **Results settle at the deadline.** Results are saved as each run ends, as now, but stay unsettled until the call's
   deadline has passed and its reports are judged. An unsettled result answers no other call. A report taken before
   the deadline withdraws the affected run's results, and its tests are left to run. A call that ends before its
   deadline leaves results that never answer.
6. **What "directories" adds over off.** It lists a reported folder when it takes the report, and judges that listing
   after the run with the run's whole evidence. That catches a name that stayed for a while and was gone by the end,
   which the end look alone cannot. Judged only at the end, it would repeat the end look.
7. **"files" counts reports as `watch = true` does.** A reported write to a read file, or a reported name added to or
   removed from a listed folder, is a change even when undone by the run's end. The rule that equal names hold
   applies only where no report says otherwise.
8. **One live view of what git shows.** The folder comparison in "directories" and the 2.1 listed-folder names carrier
   use the same view, given by cli behind an interface. It is never a second snapshot of its own.

## What changed in the SPEC

- 2.8, the `watch` row.
- 8.4, how a declared folder's names are judged while a run runs.
- 12.2:
  - the watch paragraph's opening;
  - the gone-again sentence;
  - a new paragraph for the table modes (which calls watch, `"files"`, `"directories"`, the settle window, results
    before the deadline, what the system loses);
  - the closing line that the end look and the trace hold in every mode.
- 10.6, the settle wait is no test's or file's time.
- 10.13, a settle window row. The mark's row stays for `true`.
- 15.2, a reports bullet for the settle window. The existing bullet stays for `true`.
- The exit 5 row, the `cannot-watch` fault row and a feedback row for lost reports.

## Evidence and checks

Creator's Alpha probe (`team-jin/creator/kqueue-1229/README.md`): notify 6.1.1's kqueue delivered 40 of 40 closing
marks on time, but only 70 of 80 transient filenames. A settle window helps with latency, and folder comparison can
recover differences that last. Neither catches a change reverted between observations.

The checks stay on 2.1.x, as creator's ADR lists them:
- the off and no-run paths, both scopes and the prove overrides;
- with a controlled clock and event source: one wait across many files and jobs, late delivery inside the window, zero
  delay, bounded completion under continued events, folder reconciliation and explicit watcher failure;
- one small native smoke check for each macOS backend.

## What it costs

- An opted-in call waits up to `settle_ms` once, after its last run.
- "directories" lists each reported folder the run read in, once per report. That is bounded by what the run read
  (rule 10.9).
- Unsettled results are new store behaviour: a result saved and then withdrawn within its own call. It keeps 10.5's
  promise that what a call saves, it saves before it ends.
