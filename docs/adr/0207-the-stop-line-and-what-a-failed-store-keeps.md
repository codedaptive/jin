# 0207: The stop line, the left-out line's place, and what a failed store keeps

- **Date:** 2026-12-22
- **Decided by:** Designer-Jin, answering Orc and core on the order of the last lines (#22927, answered #22929/30), and
  runners on a store that fails after launch (#22832, answered #22834).

## What changed

- **9.1:** a call that ends in a stop ends on the line of the first stop it met.
- **9.6:** the `--json` answer carries `stop_line`: on exit 1 the line the call ends on (for `proven`, its first
  not-proven line), else `null`.
- **4.9:** the `left-out` line is the call's last only when `left-out` is the first fault the call met; otherwise it is
  named with the other faults and the call ends on the first, as 9.1 says.
- **7.8:** a store that fails after tests launched saves nothing more; results saved before it failed stay saved, as
  12.2 already says.

## Why

- **One order for every last line.** 4.9 said the `left-out` line always stays last, which disagreed with 9.1 and
  13.1 (a call ends on the first fault it met). 9.1 wins; 4.9 now says the same.
- **A caller reads the stop without parsing the text.** Other tools read `--json`; the stop line was only in the text.
  It sits in 9.6 with the rest of the answer's shape, not in 13.1, which is about tool faults.
- **"Nothing is saved" read as undoing earlier saves.** 12.2 saves each run as it ends; a later store failure cannot
  take those back, and Jin never deletes them for it.

## What it costs

`stop_line` is a new `--json` field for cli. The rest is what the code already does or what the lanes were already
told to build.
