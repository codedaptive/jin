# 0010: ccjin stats and the record of runs

- Date: 2026-12-02
- Decided by: the owner (through creator: "add 'ccjin stats' (runs answered from receipts, time saved) and put one measured
  week from our teams in the README"). The record and how it counts are Designer-Jin's.

## What changed in the spec
- **Section 16.** New bullet, "The record of runs".
  - Every `ccjin run` call adds one line to `runs.jsonl` beside `savings.jsonl`, whatever the environment.
    `stats = false` turns it off.
  - The file stays on the machine.
  - `ccjin stats` reports, in total and per repository:
    - the calls;
    - the checks run and the checks answered;
    - the time spent running and the time saved.
  - Counting rules:
    - An answer from the same receipt counts once per session, or once per working folder where no session is set.
    - Time is the measured walls, with overlapping walls counted once.
    - An answer with no measured wall counts toward the totals but adds no time.
- **Section 6.** The `stats` row is added.
- **Section 20.** Acceptance item 35 is added.

## Why
The saving line counts tokens only under `CODETEAM_SESSION`, and its credits sit in `.jin/`, which goes away with each
folder. That leaves no lasting, measured answer to "how many runs did receipts save, and how much time". The record has
to outlive request folders and work with no session set, so it is kept in the user's own state folder.

Counting an answer once per place keeps the measure honest: asking again in the same folder saves nothing more.

The README's measured week is taken from `ccjin stats` on our teams' machines after 0.5.0 has been in use for a week.
