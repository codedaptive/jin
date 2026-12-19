# 0043: The MOOT-aware mode

- Date: 2026-12-10
- Decided by: the owner, who required the mode through creator (#8374) and Orc-Jin (#8375): "all the tools should become
  moot aware mode that can log agentic trends and states into moot". He set its frame: off by default; switched on
  in the tool's own config or by an environment variable; it reaches MOOT through MOOT's own CLI or MCP, called only
  when the mode is on and MOOT is present; and the tool works exactly as before without MOOT. Designer-Jin designed
  the rest while the owner is away. It is on the owner's review list, and he may change any of it.

## What changed in the spec
- **Section 16, a new rule: the MOOT-aware mode.**
  - **The switch.** It is off by default. `moot = true` in `~/.config/ccjin/config.toml` turns it on.
    `CCJIN_MOOT=1` or `CCJIN_MOOT=0` in the environment decides it for one call. MOOT is present when `mootx01` is on
    the `PATH`.
  - **Without it.** With the mode off or no MOOT, Jin starts nothing more and writes nothing more. With both, the
    call's output, `--json`, exit code and receipts are still unchanged.
  - **Events.** A `run`, `learn` or `reproduce` call files one memory of events when it met any: flaky tests;
    broken, hung or unavailable runs with their reasons; disputes; reruns caused by a new tool version or another
    platform; paths `learn` found outside a cover, and programs it could not watch; receipts that did not reproduce.
    A call that met none files nothing.
  - **The trend.** Once a day for each repository, Jin files the day's summary from the record of runs: calls, checks
    run and answered, the share, the time spent and saved, and the checks that fail, flake or break most.
  - **How it files.** Each memory is one `mootx01 query file_memory` call, started through `procio` at
    `ccjin/<repository>`. All the filings of one call share a 10-second limit. A filing that hangs pauses the mode
    for an hour.
  - **Scrubbed.** A memory is scrubbed as a shared receipt is.
  - **The details the build needs.** Section 16 also sets these, as Coord-cli asked (#8390):
    - the files `moot-days` (a day and a repository to a line) and `moot-paused` (the pause's end);
    - each memory's event time;
    - the commit an event names (`HEAD` in full);
    - what a reproduce that disagreed names.
- **Section 17, "With MOOT".** One paragraph on where MOOT sits in the family.
- **Section 20, item 38.** The acceptance cases, with a stand-in `mootx01`, so that no test needs MOOT running.

## Why
- **What a team learns from.** Each receipt already holds what one run found. What no single receipt shows is the
  pattern over weeks: the test that flakes every few days, the machine whose disk keeps filling, the compiler update
  that reran everything, the check whose cover keeps missing a fixture, and the share of asks a receipt answered.
  Those are the "agentic trends and states" The owner named for Jin: "flaky tests, reruns and receipt reuse". The events
  are the states, and the daily summary is the trend.
- **Events only where something happened.** This machine makes about 2,400 `ccjin run` calls a day, so a memory for
  each call would bury MOOT. A `proven` or `failed` check is the normal work, and the trend counts it. A flaky test, a
  broken run or a gap in a cover is what a team wants to find again later.
- **The trend from the record of runs.** `ccjin stats` already counts exactly this from `runs.jsonl` (section 16), so
  the summary adds no second count that could disagree with it. The record is the machine's own, so with
  `stats = false` there is no trend, and the switch that stops the record still means what it says.
- **MOOT's command line, not its MCP server.** `mootx01 query <verb>` issues one MOOT call from the command line.
  Calling MCP would put a JSON-RPC client into `ccjin` to do the same thing. `procio` already starts every program
  Jin runs, with a time limit and a kill, so MOOT is one more program. The caller's environment is passed through
  because MOOT finds its estate under the caller's home, not in a scratch home.
- **Exactly as before.** the owner's frame is that the tool works exactly as before without MOOT. With the mode on, the
  answer is written first, and a filing can neither fail the call nor change its exit. The one cost is time. The
  shared 10-second limit bounds it, and the hour's pause keeps a hung MOOT from charging every later call.
- **Scrubbed as a receipt.** A memory may leave the repository, so it follows the rule that already governs what
  leaves it: a receipt's scrubbing.
- **In today's lanes** (Orc-Jin's placement). `cli` decides when to file and what, as it already writes the record of
  runs. `procio` runs `mootx01`. A new crate would change the team's manifest, which is the owner's.

## Considered and left out
- **A line saying the mode is on but MOOT is missing.** That would change the output in a mode the owner said leaves Jin
  exactly as before. `which mootx01` answers the question.
- **A queue that keeps unfiled events for later.** The trend is made again from the record of runs, so a lost event
  costs a detail and never the pattern. A queue would be state to keep, lock and bound, for little gain.
- **Failing tests as events.** They are the normal day's work, and too many to file. The trend names the checks that
  fail most.
- **MOOT facts instead of memories.** A fact such as "this test is flaky" would need retiring when it stops being
  true, and Jin would have to read MOOT to know. Memories are filed and left alone, and MOOT's recall finds the
  pattern.
