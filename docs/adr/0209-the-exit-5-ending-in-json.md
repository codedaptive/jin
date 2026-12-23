# 0209: The exit-5 ending has its own field in `--json`

- **Date:** 2026-12-22
- **Decided by:** Designer-Jin (#23072), answering Orc on core's question where a told stop's line goes in `--json`
  (#23066). Core's pick, to keep it among the not-run lines, was overruled.

## What changed

- **9.6:** the `--json` answer carries `work_stopped`, always present: on exit 5 the call's last line (the bound
  passed, Jin was told to stop, a run was not kept, or a receipt no longer held), the same text as the report's; on
  any other exit `null`.

## Why

- **One home for each exit's ending.** Exit 1 ends on `stop_line` (ADR 0207) and exit 4 on `fault` (rule 13.1). Exit 5
  had none, so a caller would have had to search the text, or other fields, for why the work stopped and what to do.
- **Not `stop_line`.** Rule 9.1 says exit 5 is not a stop. Putting its line in `stop_line` would make a caller that
  treats a stop as a failure treat an unfinished call as a failed one.
- **Not the not-run lines.** Those name nodes left to run. The call's ending is not a node, and Jin already empties
  them when it was told to stop.

## What it costs

One field in the report's `--json`, and a test row for each exit.
