# Tensile

Tensile (`tn`) runs what a repository declares as its checks-by-running and keeps a receipt for each run. Tessera
reads the pieces, Mortar sets them, Temperare checks that they are true, and Tensile shows what they hold under load,
and keeps the record.

Mission: `~/dev_docs/forge-design/MISSION-tensile-2026-11-20.md`. Built by team-tensile, a codeteam-jj (v5.5) team.

A Cargo workspace, one crate per lane: `procio` (the one place that runs another program), `checks` (the check
file), `receipts`, `runners`, and `cli` (the binary `tn`).
