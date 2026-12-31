# 0152: When a runner learns its versions

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #12762 (runner-tool-versions, Orc #12743). It amends ADR 0149's
  wording on when versions are learned.

## What changed

- **Rule 12.5** now says when a runner learns its tools' versions.
  - Once per call, and only in a call where it saves a result.
  - From a question it already asks, or from its run's output, where they give the versions: `rustc -vV`, and
    pytest's session header line. Otherwise from one question to its tool.
- **A version question that fails is never a fault.** The call then knows the versions only in part.
- **Versions known only in part are treated as unknown.** A result saved with them counts as current, and a call
  that knows them only in part removes nothing by version for that runner. So knowing `rustc` without `cargo` is not
  "learned".

## Why

- **ADR 0149 said "with the questions it already asks".** Only Cargo asks one, `rustc -vV`. pytest and Swift ask none,
  so the words could not be met.
  - Learning versions only in a call that saves keeps planning calls and answers from the store free of new
    processes.
  - pytest prints its versions at the head of every session, so reading that line costs nothing. One question per
    call is cheap beside a build.
- **Unknown in part counts as unknown.** A partial set of versions would be a value of its own. Later it would look
  "first recorded before" the full set, and its results would be pruned for a version that never changed. Treating
  it as unknown keeps such results and prunes nothing on a guess.

## What it costs

- One `cargo -V` or `swift --version` per call that saves Cargo or Swift results.
