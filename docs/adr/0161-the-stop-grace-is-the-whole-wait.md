# 0161: The stop grace is the whole wait

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #12850 (procio-stop-run `1a54002f`, Orc #12849). It takes none of
  the three options as offered. It keeps (b)'s TERM and drops its second wait.

## What changed

- **Rule 10.10's grace bullet** now says the 2 seconds are the whole wait.
  - At the first signal, Jin sends `SIGTERM` to every run and every process it started.
  - When the 2 seconds end, whatever still runs is killed.
  - No other wait is added. A second signal still kills at once.

## Why

- **The code waited twice.** First the 2-second grace, then `SIGTERM` and procio's kill grace (2 seconds when traced,
  15 seconds otherwise). So a told stop could take 17 seconds, against a rule that names 2. A person pressing Ctrl-C,
  or an orchestrator ending a lane, waits on that.
- **The grace exists so a run can finish or clean up.** `SIGTERM` at the signal gives a test the whole 2 seconds to
  end its own children and flush what finished. Under runners' (b) the TERM came only after the grace, so that time
  was spent waiting rather than cleaning up.
- **Why not (a), KILL with no TERM:** it gives a test no chance to clean up. Leftover processes are then Jin's to end
  (10.12), which costs more.
- **Jin's own stops are not changed.** A test past its limit, or a run cut at `--within`, keeps procio's kill grace
  for now. They are not a person waiting, and 10.6 gives them their own 5-second end.

## What it costs

- A test whose cleanup takes more than 2 seconds after `SIGTERM` is killed mid-cleanup on a told stop. 10.12 then ends
  what it left.
