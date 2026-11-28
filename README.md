# Code Chi Jin

Code Chi Jin (`ccjin`) runs what a repository declares as its checks-by-running and keeps a receipt for each run.
Tessera reads the pieces, Mortar sets them, Temperare checks that they are true, and Jin shows what they hold under
load, and keeps the record. A repository declares its checks in `jin.toml`; the receipts are committed under
`validation/jin/`, and the local store is `.jin/`.

Spec: `docs/spec/SPEC-jin.md`. Mission: `~/dev_docs/forge-design/MISSION-tensile-2026-11-20.md`. Built by team-jin,
a codeteam-jj (v5.5) team.

A Cargo workspace, one crate per lane: `procio` (the one place that runs another program), `checks` (the check
file), `receipts`, `runners`, and `cli` (the binary `ccjin`).
