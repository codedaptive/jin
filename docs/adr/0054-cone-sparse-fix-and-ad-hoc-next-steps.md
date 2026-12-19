# 0054: The sparse fix in a cone folder, and an ad hoc check's next steps

- **Date:** 2026-12-11
- **Decided by:** Designer-Jin, while the owner is away, on the cli lane's question (#8918, after wo-cli-149b, ADR 0049). The
  cli lane's three picks are confirmed. The cone form is widened past the dash case after a check against git 2.56.0.

## What changed in the spec

Section 5 and section 8, the sparse refusal's git step:
- A path that starts with `-` gets `/` before it in a non-cone folder and `./` before it in a cone folder.
- Git's escapes are made only in a non-cone folder.
- In a cone folder, git takes folders only:
  - each path is written as it is, from the folder `ccjin` ran in;
  - a left-out file is named by its folder, each folder once, and a folder under another named folder is not named;
  - a left-out file at the top of the repository is not named; where only top files are left out, the step is
    `git sparse-checkout reapply` (added the same day, Coord-cli #8930);
  - a path that holds any of `* ? [ ] \` makes the command carry `--skip-checks`.

Section 4, a check with no file:
- A next step that shows an ad hoc check names its receipt, `ccjin show <receipt>`. Section 9's flaky step does the
  same.
- A receipt is an ad hoc check's when its whole definition is the one its words make.

## Why

ADR 0049 wrote `/` for a dash-led path in a sparse pattern. That holds only in a non-cone folder. A throwaway
repository on git 2.56.0 gave:

| Mode | Path given | Result |
|---|---|---|
| cone | `/-x` | refused: "specify directories rather than patterns (no leading slash)" |
| cone | `./-x` | brought in |
| non-cone | `/-x` | brought in |
| non-cone | `./-x` | accepted, matched nothing |
| cone | `a\*b` | refused: "specify directories rather than patterns" |
| cone | `a*b` with `--skip-checks` | brought in `a*b`, not `ab` |
| cone | `a\*b` with `--skip-checks` | matched nothing |
| cone | `out/data.txt` | refused: "is not a directory" |
| cone | `out`, with `top.txt` marked skip-worktree and gone | brought in `out/f`, and `top.txt` came back too |

So in a cone folder git escapes the path itself. Escaping it first makes it match nothing, and without
`--skip-checks` git refuses any path holding a pattern character. Cone mode cannot bring in one file, so the fix names
the file's folder. That brings in the folder's other files, which is what cone mode is for.

An ad hoc check has no id a selector can name (section 4), so `ccjin show` cannot find it by its words. Its receipt id
always works. A `--failed` receipt carries no mark that it came from an ad hoc check. The cli tells by comparing the
whole definition with the one the words make. A declared check that matches in every field gets
`ccjin run -- <words>`, which runs the same command. That costs a store-only receipt, never a wrong verdict. A mark
in the receipt would change the receipt's format for that one case.

## What it costs

A cone fix for one left-out file brings in its whole folder. That is cone mode's own rule.
