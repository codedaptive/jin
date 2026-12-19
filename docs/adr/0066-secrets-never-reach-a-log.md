# 0066: Secrets never reach a log

- **Date:** 2026-12-12
- **Decided by:** creator, as a security fix-forward under rule 12, after a failing test printed its process
  environment and the run's log in `.jin/logs/` kept the session's keys. Severity 2 was set by Designer-Jin. The owner, the
  same day: none of those values mattered, so the scrub is good hygiene for 1.0.0 final, not a gate on the tools in
  use. The details below are Designer-Jin's, while the owner is away.

## What changed in the spec

- Section 11: the run's output goes whole to the log "with secrets taken out", and a new rule, "Secrets never reach a
  log", says what is taken out and where.
- Section 5: the closing lines of a failed run's output are shown with those secrets taken out, where before they were
  "not scrubbed".
- Section 20: acceptance item 47.

## Why

The log was kept whole because it is the evidence of the run, it stays on the machine and it is git-ignored. But it is
read and shown: `ccjin show --log`, a failed run's closing lines and `--live` put it in front of agents, whose
transcripts outlive the session, and the folder that holds it is copied and backed up. A key in the environment is
only in memory for the session; in the log it is on disk with no end date.

Two lists of words are used, on purpose. Names in the run's environment, and any `NAME=` or `NAME: ` in the output,
are judged by the wider list `KEY`, `TOKEN`, `SECRET`, `PASS`, `AUTH`, `CRED`, which catches the names teams use
(`MOOT_VM_PASS`, `AA_API_KEY`). Matching is by name, so a word such as `KEYBOARD` costs at most one value in a local
log. The shared receipt's list stays as it is, since that text travels and its scrub is already settled.
The value of a variable with such a name is also taken out wherever it appears, at 8 characters or more, since a test
can print its environment as JSON or print a value with no name in front of it. A shorter value is taken out only
after its name: taken out everywhere, it would cut into ordinary words.

Paths, the host name and the person's name stay in the log, unlike in a shared receipt: the log does not leave the
machine, and a log with its paths taken out is no use for finding a failure.

## What it costs

A value printed with no name in front of it and shorter than 8 characters stays in the log. A log can lose a value
that was not secret, when its name holds one of the words. The scrub runs line by line, so a secret broken across two
lines of output is not seen.
