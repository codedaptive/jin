# 0017: `ccjin clean`'s option, exit codes and last line

- Date: 2026-12-03
- Decided by: Designer-Jin, on cli's question while it builds `ccjin clean`, taking cli's picks for the option and
  the exit codes and changing its pick for the last line. Section 6 said what `ccjin clean` removes. It did not name
  the option, and section 9 did not give the verb's exit codes.

## What changed in the spec
- **Section 6, the `clean` row.** The age is set with `--older-than <time>`, which takes the same time values as
  `--max-age` and `--since` (s, m, h or d).
- **Section 9, after `ccjin init`'s line.** `ccjin clean` uses the same table:
  - 0 when the sweep is done, also when nothing was old enough or there is no store;
  - 2 for a usage error, an age it cannot read, or a folder that is not a git repository;
  - 5 when the store cannot be read or a file it should remove could not be removed.

  Its report says how many logs and moved results files it removed and that receipts are kept, or that nothing was
  older than the age. A sweep that stopped part way names what it had removed and the file it could not remove. The
  last line is `ccjin run`, or after a 5 the reason and "run ccjin clean again". It never suggests a shorter age.

## Why
A new option name keeps `--max-age` to the one meaning it has on `ccjin status` and `ccjin proven`: how old a `fresh`
check's receipt may be and still count. The exit codes follow `ccjin init`'s, the other verb that only reads and
writes the disk. A store that does not exist holds nothing to sweep, so it is not a failure.

cli proposed a last line that, when nothing was old enough, offered the option with a shorter age. Agents follow the
last line. That line would have them sweep logs and moved files that no one asked to drop, and section 7 keeps that
evidence until the caller chooses to remove it. So the last line sends the caller back to work, as `ccjin stats`'s
does.
