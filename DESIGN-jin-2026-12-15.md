# Jin: the design (Bob, 2026-12-15)

This page is the requirement. Where the Jin 2.0 specs disagree with it, this page wins.

## What Jin is

A command an agent or a person runs in place of running tests, like lint. Given a change and a level, it runs the
tests that change needs, says which tests it did not run and why, and points out tests that are not earning their
place. It reports and exits with a code. It never decides what a result blocks, knows no owners, gates, teams or
folders to widen. Those belong to the caller.

Its purpose is to stop agents writing tests with no value, and to stop them rerunning tests because "only a run I
made can be trusted".

## The tree

- The repository is a tree: the repository, its zones (kits, libraries), the units inside them. The depth is not
  fixed.
- Every test has a level and faces inward. A ZUT tests one unit. A ZIT tests units of one zone working together. A
  test across zones is at the next level up, and the top level is repository-wide. ZUTs and ZITs never leave their
  zone.
- A test declares its level in its file (`codechi:test <level>`, read by Ting). Jin refuses to run a test file with
  no declaration and says which line is missing.

## Receipts

A receipt says: these tests of this node, at this level, passed on this code. It holds the hash of the code it
covers and the receipts below it that it relied on. Receipts live in Jin's database, never in the tree.

A receipt goes stale only when the code it covers, or the test itself, is edited. A new compiler, tool or package
changes nothing: untouched code is not being worked on.

## The one procedure, at every level

1. If this node's receipt matches the current hashes, trust it. Look no deeper.
2. If not, go down one level and do the same for each child.
3. If a child fails, this node is blocked. Report it and stop.
4. When every child holds, run this node's own tests that the change reaches, and write the receipt.

- A missing receipt is treated as a stale one. There is no first recording and no baseline: receipts appear where
  work happens and spread upward as each level is asked.
- Jin run at a level covers that level and everything below it, inside the zone it was run in. It never looks above.
- When a change reaches the zone's public interface, Jin says so and stops there. The level above acts on it.
- A full run is this procedure started at the root, asked for by a person. No rule starts one.
- Jin never falls back to running more. When it cannot decide, it refuses and names the cause. It never reruns a
  test whose receipt holds, pass or fail, and has no option that forces it.
- A file left out of a sparse checkout is its git index entry, unchanged, never missing.

## Jin and Ting

Jin sits above Ting and asks it three things: what a change reaches (blast radius), which files are tests and at
what level, and whether code reaches another zone through its interface or around it. Jin parses no source code and
builds no graph of its own.

- Where code goes through the interface, the level above trusts the zone's receipt and reruns only when the
  interface changes.
- Where code goes around the interface, the receipt is not trusted for that connection: the test above reruns, and
  Jin says why each time.
- What a test was seen to read on earlier runs adds to Ting's answer (a data file, for example). It never replaces
  it and is never the boundary of what a folder is responsible for.

## What is kept, and what goes

- **From version 2 (`cjin`), the body:** the small crates and their contracts, the database store, one identity per
  test, result ids, disputes and `forget`, the runners, never a fallback.
- **From version 1 (`ccjin`):** levels, and reading a left-out file from the index.
- **Removed from version 2:** the recording run and the refusal to work without one, selection by read set alone,
  the Python environment fingerprint, tool-changed batches, lock-file and toolchain rows, whole-repository planning
  that loads all history, the prove over a whole publication tip, and Jin's own import-depth graph.
- **Removed for good:** receipt files in the tree, the `.jin/` folder, hand-written covers, any text naming Wuji.

## Until Ting records declarations

Jin can start without the Ting change: the level comes from a setting per test root in `jin.toml`, replaced by the
declaration when Ting has it.
