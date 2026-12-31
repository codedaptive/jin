# 0149: What retention records: versions and holders

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-store's #12728 (preflight RED on #12710, retention). It fills the two inputs
  that ADR 0142's rule 12.5 used without saying where they come from. It takes store's picks 1 to 7, and adds the
  live-branch holder and the per-runner limit.

## What changed

- **Rule 12.5** says:
  - **That a toolchain is retention only.** The versions are never an input and never make a result stale (4.16
    stands). A result with no recorded versions counts as current, so a store from before this rule drops nothing for
    this reason.
  - **Which versions count.** The versions the runner's tools report: `rustc` and `cargo`; Python and `pytest`;
    `swift`.
    - They are learned once per call with the runner's existing pre-build questions, and saved with each result.
    - "Older" means first recorded in this store before the current versions. Jin never parses or orders version
      numbers.
    - A call removes older-version results only for runners whose versions it learned.
  - **Who needs what.** Each `prove` records its folder (the worktree path), its `HEAD` commit, and what it confirmed
    or saved. This goes in the write that already ends the call, never in an extra write.
    - A folder's newest call replaces what that folder recorded before, and the newest call at a commit replaces what
      that commit recorded before.
    - Verbs that write nothing record nothing.
    - A folder is live while `git worktree list` names it and it is on disk. A commit is live while a local branch
      points at it.
    - Git is asked once per pruning call. When git does not answer, that call prunes nothing, and this is no fault.
- **The "untrusted" sentence goes.** It said a newer compiler makes older results untrusted, which 4.16 denies.

## Why

- **4.16 and 12.5 are both Bob's, and they do not conflict once they are read apart.**
  - 4.16 (design) says when a result goes stale: never for a compiler.
  - 12.5 (#12681) says how long the store keeps a result: an older compiler's results go first.
  - The versions are recorded beside a result, never among the inputs it is compared on. So 14.2's removed toolchain
    rows stay removed, and no new compiler ever makes a test rerun by itself. A test reruns only when its result has
    been pruned, which is 12.5's stated cost.
- **"First recorded" in place of "older version".** Version strings across nightlies, betas and distributions do not
  order reliably. Two worktrees that pin different toolchains share one store, so they must not prune each other's
  results back and forth. The live clause protects each folder's newest results, and first-seen order makes the
  genuinely newer toolchain the current one.
- **Per runner.** A call that never asked `rustc` knows nothing of the Cargo toolchain, so it must not prune by it.
- **The holder rides the write the call already makes.** An answer from the store stays read-only, and the cost is a
  few rows in a write that happens anyway.
- **Store stays below the interface (house rule 3).** cjin works out the folder, commit, live set and versions through
  git and the runners, and hands them to store as plain data. Store never runs git.

## What it costs

- A schema change (store v9): a version column beside each result, and a holder table shared by results and
  receipts. Callers in discovery, launch, procedure and cjin pass the new fields at save.
- The first pruning after the upgrade has no holders yet, so it keeps only the 5 newest codes and the receipt bases.
  A live folder on older code reruns once.

## For Bob to check

- Is the reading of 4.16 against #12681 right: versions decide retention only, never staleness?
