# 0005: A path selects the checks that cover it

- Date: 2026-12-01
- Decided by: Bob, in the ccjin rollout plan (`~/dev_docs/forge-design/ccjin-rollout/PLAN.md`: "`ccjin run <paths>`
  runs only the checks covering those paths"). Recorded by Designer-Jin, on Orc-Jin's report.

## What changed in the spec
Section 6, `ccjin run`: a path selected only the checks declared at or under it. It now also selects the checks whose
`covers` or `also` take in a file at or under it. A check with no `covers` covers the whole repository, and a path
selects it only when it is declared at or under that path (as amended below). `ccjin status` selects by path the
same way; `ccjin proven` takes a commit, not paths, and is unchanged.

## Why
The rollout asks each team to run the checks covering the paths it changed. `ccjin init` writes every check into
the top `jin.toml`, so under the old rule `ccjin run crates/a` selected nothing (exit 2 on 0.3.0), and a team had to
split its file by folder before path selection did anything.

## Detail (same day, asked by Coord-cli; decided by Designer-Jin)
The cover a path is matched against is the set the receipts hash: `covers`, `also`, the file `run` starts and the
runner's pin files. A `"package"` cover that cannot be resolved keeps its check selected, so the `broken` report
shows. "A path matching nothing" no longer gives exit 2; a selector that is no check id and no path git tracks
does.

## Amended (same day, asked by Orc-Jin; decided by Designer-Jin)
A check with no `covers` is selected by a path only when it is declared at or under that path. Otherwise a whole-suite
validation check with no `covers` (Tessera's `full-suite`) would start on every `ccjin run <path>`, which is the waste
the rollout removes. A team that does want a check picked by every path writes its covers explicitly.
