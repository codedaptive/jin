# 0007: A receipt answers only for this machine's platform and tool versions

- Date: 2026-12-02
- Decided by: the owner (through creator: "bring the code up to the promises; never weaken the promises to fit the code";
  "a receipt answers only for the same tool versions and platform as now; an explicit flag may widen it"). The
  mechanics are Designer-Jin's.

## What changed in the spec
- Section 8 now adds a condition for a receipt to answer: it must be from this machine's platform and this machine's
  tool versions. `ccjin run` and `ccjin status` check this by default.
  - A tool recorded as `(unreadable)`, or one whose version can't be read now, never matches.
  - The newest receipt on a platform still governs, and it answers only where its tool versions match too.
  - `--anywhere` widens one call.
  - `--here` is still accepted on `run` and `status` and changes nothing there.
  - `ccjin proven` still counts any platform and tool versions unless asked with `--here`.
- Section 6 changes the `run`, `status`, `proven` and `checks` rows to match.
- Section 8's table gains a "Yes" row for the platform and the tool version.
- Section 12 explains the difference between proven and run/status.
- Section 19 item 2 is amended.
- Section 20 changes acceptance item 21 and adds item 32.

## Why
The README promises that a check runs again when "the tools or the platform" change. The code matched them only under
`--here`, so a new compiler was answered by a receipt made with the old one.

The key stays made only of what is in the repository. The platform and tool versions are matched beside the key, not
put inside it. That keeps the charter's "always true" 4 intact: `ccjin proven` gives the same answer about a commit in
every clone, because it reads the commit and not the machine.
