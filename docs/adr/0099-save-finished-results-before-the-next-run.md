# 0099: Save finished results before the next run

- **Date:** 2026-12-18
- **Decided by:** the owner, from the nextest study he commissioned. Astra 6.3 designed it and Fable 5.2 reviewed it over
  three rounds, ending with no disagreement, checked at Jin 4dcb5b7a (creator #11556; moot e46baa13). Designer-Jin
  wrote it into the spec.

## What changed

Rule 12.2 is replaced. Results are saved as each run of a test file ends:
- before a retry of any of its tests (rule 5.10);
- before the next part of a Cargo file split under rule 10.9.

A run made again to learn what a newly found program was built from supplies no pass, and a failure it reported is
kept (rule 4.21). A result from a killed or stopped run is saved as one from a run that ended. No receipt is written
from a run Jin stopped.

## Why

A later launch can fail or be stopped after an earlier one has established a failure. Saving first keeps that
evidence and saves needless reruns. At 4dcb5b7a a split Cargo file gathers its parts before saving
(`cjin-runner-cargo/src/file.rs:57-70`), and a later fatal part drops the earlier ones (`merge_runs.rs:14-19`).

## What it costs

More store writes for broken and split file runs.
