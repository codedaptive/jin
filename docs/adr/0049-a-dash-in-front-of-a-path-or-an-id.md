# 0049: A dash in front of a path or an id

- **Date:** 2026-12-10
- **Decided by:** Designer-Jin, confirming Coord-cli's picks (#8767), found while the cli lane built the quoting of
  section 5 (wo-cli-149).

## What changed in the spec

- **Section 5, next steps.** A path that starts with `-` used to get `./` before it for every command. Now each command
  gets the form it takes:
  - `git add` and `ccjin`: `./` before the path, as before.
  - `git sparse-checkout add`: `/` before the path. That command reads the path as a pattern, and git stores `./-y/f`
    as a literal pattern that matches nothing.
  - `jj sparse set`: `--add=<path>`.
  - `ccwuji need`: the path as it is.
  - jj and ccwuji refuse a `.` component, so neither is given `./`.
- **Section 8, the sparse refusal.** The jj fix writes `--add=<path>` for every path. `jj sparse set --add -x` reads
  `-x` as an option of its own; `--add=-x` does not.
- **Section 4, rules for the file.** A check id may not start with `-`. A file that has one gets an error naming its
  place, with the fix: rename it.
- **Section 4, with no file.** A next step that runs an ad hoc check again is `ccjin run --` followed by the command's
  words, each written for `sh`, never `ccjin run` and the id.

## Why

Section 5 says a command in a next step works when pasted where `ccjin` was run. The cli lane tried each command with
a path that starts with a dash. `./` worked for some commands and failed for others:
- git's sparse pattern matched nothing;
- jj and ccwuji refused the `.` component;
- jj read `--add -x` as two options.

The rule keeps its aim, that no command reads a path as an option, and each command gets its own form.

An id that starts with a dash cannot be run by name, because `ccjin run -unit` reads `-unit` as an option and exits 2.
Quotes do not help, because the shell removes them before `ccjin` sees the id. Refusing such an id when the file is
read names the problem where it can be fixed. The ids already have rules of this kind: section 7 limits which ids can
name a receipt folder.

An ad hoc check's id is its command's words joined by spaces. Selectors name only declared checks, so `ccjin run` with
that id, quoted or not, selects nothing. Running the command again with `ccjin run --` does work, and finds the same
receipt.
