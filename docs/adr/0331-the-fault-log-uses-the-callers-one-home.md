# 0331: The fault log uses the caller's one home

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-cli (#42858, Kong sev 1). Bob may overturn it.
- **Replaces:** ADR 0328's paragraph keeping rule 13.5's own home wording.

## What changed

- **Rule 13.5:** the fault log's home folder is the caller's own, as rule 8.6 takes it: `$HOME`, or on Windows
  `%USERPROFILE%`, where `$HOME` is never read.

## Why

0328 kept 13.5's `$HOME`-first wording on the ground that the log's place follows a rule shared by the code-chi
tools. No other tool's code on hand writes that log or states such a rule, so the ground was not there. With both
variables set on Windows, Jin then put a `~/` entry and its state under one folder and its fault log under another.
One home for the whole call removes that split.

## What it costs

On Windows with `HOME` and `USERPROFILE` naming different folders, a tool that reads `HOME` first writes its faults to
another log than Jin's. That tool's owner can align with this rule.
