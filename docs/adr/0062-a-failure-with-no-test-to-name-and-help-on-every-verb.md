# 0062: A failure with no test to name shows its output's last lines; `--help` on every verb

- **Date:** 2026-12-11
- **Decided by:** Designer-Jin, on Grok Bot's field findings (creator #9316, #9317 items 1 and 4), settled once the
  stop lifted (Orc-Jin #9570) and on cli's question #9582.

## What changed in the spec

- Section 5: a `failed` check whose report names no failing test shows the last 20 lines of its log that are not
  blank, indented and cut at 400 characters, under `last <n> lines of its output:`; `--json` gives them as `log_tail`.
  Only where the log is on this machine. An example.
- Section 16, Surface: `--help` or `-h` before any `--`, on any verb, prints the reference and exits 0.
- Section 20: acceptance item 44.

## Why

Grok Bot ran a `kind = "command"` check that failed and got `failed ... not counted` and nothing else: the verdict
with no reason, and a second command to find it. A check that names its failing tests already shows why; one that
cannot name any shows nothing. The closing lines of a failed command's output are where build tools, linters and
scripts print what stopped them, and 20 lines hold a compiler's last error and the tool's summary without filling an
agent's context; the whole log is one `ccjin show --log` away. A check whose counted tests all passed while its
command failed is in the same state, so the rule is "names no failing test", not "not counted".

The lines are the caller's own run, read from the log on the machine that ran it, as `--log` shows it; nothing of
them goes into the shared receipt, so they need no scrubbing.

`ccjin init --help` answered "unknown option". Every verb, not only `init`, takes `--help`, as the other tools do.
Only what comes before `--` is read for it, so an ad hoc command's own `--help` still reaches the command.

## What it costs

A failed check with no test to name prints up to 21 more lines. A path selector that is exactly `-h` or `--help` is
written `./-h` or `./--help`, as section 5 already writes a path that starts with `-`.
