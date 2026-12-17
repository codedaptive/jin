# Jin design: rulings 6 (2026-12-15, order k7)

Part of the design, after rulings 5. Where they differ, these win. Bob may overturn any.

47. (replaces ruling 13; Bob) **Jin has no batch caps.** No limit on the number of tests in a run, no estimated-time
    fitting, no built-in wall deadline. `prove` runs every selected test to the end.
48. **`prove` says the size before it runs:** how many tests, the estimated time from stored durations, and the
    changed files that selected the most tests, largest first. `--plan` says the same from what is known without
    building, and says so where a count is not yet known.
49. **The caller bounds a call.** `--within <time>` (for example `150s`) counts everything from the start of the
    invocation, stops cleanly before launching a test it has no time to finish and save, and exits 5 with the same
    command to repeat. It is allowed with `--full`. Without `--within`, nothing stops the run. A failure or a
    refusal outranks exit 5. An invocation that could launch nothing says why instead of asking to be repeated.
50. **`--jobs <n>`** sets how many test files run at once in one invocation. The default is 1. Jin does not look at
    the machine's memory or load, and does not wait for other `cjin` processes: how many run at once on a machine
    is the caller's to limit.
51. **Results are saved as each file's run finishes,** not at the end, so a killed or stopped run keeps what it
    finished and a long run holds little in memory.
52. **The 30-second limit on one test stays,** as an error for that test and feedback that it is slow. A build has
    its own limit, separate from any `--within`.
53. **Jin asks no questions.** It prints facts, takes options and returns an exit code.
