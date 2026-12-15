# PLAN k1: rebuild Jin to the design of 2026-12-15

## The cjin crates

- **Kept:** cjin-batch (drop the unused worker width), cjin-config (levels per root are in), cjin-diff, cjin-execution, cjin-outcome, cjin-runner, cjin-runner-cargo, cjin-runner-pytest, cjin-runner-contract, cjin-tracer, cjin-tracer-contract, cjin-tracer-procio, cjin-tree, cjin-limits (until the caps are ruled on).
- **Deleted:** cjin-depth (done); cjin-plan, replaced by cjin-procedure, since it plans over all history.
- **Changed:**
  - cjin: `prove --level` runs the one procedure at the zone it runs in.
  - cjin-acceptance: scenarios per level, receipt and interface stop.
  - cjin-cases: a test carries its node and level.
  - cjin-discovery: lists only the tests of the nodes the procedure visits.
  - cjin-evaluator: worktree rows only; stops writing tool rows.
  - cjin-rows: drops the OUT, PROGRAM and tool DECL kinds.
  - cjin-feedback: names tests not earning their place.
  - cjin-report: what did not run and why, a blocking child, an interface reached.
  - cjin-repo, cjin-repo-contract, cjin-repo-git: hash a node's code; a left-out file is its index entry (port `receipts/src/cover/entry_digest.rs`).
  - cjin-store, cjin-store-contract: receipts; history read per test, never all of it.
  - cjin-store-db: schema 3 adds receipts and drops claims, recordings and imports.

## New parts

- **cjin-nodes**: the tree of nodes (repository, zones, units) and their levels, from Ting's answers and, until Ting records declarations, `jin.toml`. Pure logic.
- **cjin-receipt**: a receipt (node, level, tests, hash of covered code and tests, child receipts relied on, outcome) and its hash. Pure. Stored through new cjin-store operations in cjin-store-db and store-memory.
- **cjin-procedure**: the one procedure, over the Store, Ting, Repo and Runner interfaces.
- **cjin-ting**: the interface for the three questions; **cjin-ting-cli** implements it with `ccting … --json`; **ting-fake** stands in; **cjin-ting-contract** holds the tests both pass.

## Jin's three questions in ccting today

1. **Reach of a change:** `ccting blast --base <ref> --format json --depth all`; `ccting affected <files> --json` (depth capped, default 5); `ccting impact <symbol> --json`.
2. **Test files and their level:** `ccting affected --filter <glob>` takes the test pattern from the caller; `ccting files --json` lists files. Nothing reads `codechi:test <level>`. **Missing.**
3. **Through the interface or around it:** `ccting reachable <symbol> --json` says whether a caller may sit outside a folder; `ccting imports <file> --json` lists imports. Ting knows no zone or public interface and gives no verdict per edge. **Missing.**

## Build steps, each leaving the workspace compiling

1. Store: schema 3; history read only for the tests asked about.
2. cjin-ting: trait, types, ting-fake, contract tests.
3. cjin-ting-cli over `blast`, `affected`, `reachable`, `imports`; contract tests on an indexed fixture.
4. cjin-nodes from `jin.toml` levels and Ting's files.
5. cjin-repo-git: a node's code hash from the index plus worktree edits; a left-out file read from the index.
6. cjin-receipt and the store's receipt operations.
7. cjin-procedure with stand-ins, one test per rule: trust, descend, block, run and write, interface stop, around-interface rerun, refusal.
8. Wire `cjin prove --level` to the procedure; delete cjin-plan; report what did not run and why.
9. Read declarations from Ting once it records them; refuse a test file with none, naming the missing line; retire `jin.toml` levels.
10. Feedback on tests not earning their place; acceptance scenarios.

## What I could not make sense of

- **Level order.** "That level and everything below" needs an order of level words, but the depth is not fixed and `jin.toml` gives one word. The first cut matches the word exactly.
- **Zone and unit** in a Cargo workspace like this one: a crate, a group of crates, a file?
- **A receipt's hash**: Ting's reach of the node, the traced reads, or their union? "Adds to Ting's answer" suggests the union.
- **Partial runs.** Rule 4 runs only the reached tests. Does the new receipt cover the untouched tests through their older receipts?
- **Caps.** Batches of 60 tests or 5 minutes end in exit 5; the design neither keeps nor removes them.
- **`forget`** is kept, yet no option may force a rerun of a held receipt. Is clearing an error such an option?
- **Code outside the repository.** A path dependency outside the worktree now never makes a result stale. Is it code the receipt covers?
