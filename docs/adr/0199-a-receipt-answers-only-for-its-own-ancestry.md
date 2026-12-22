# 0199: A receipt answers only for its own ancestry; what a receipt and a result cover

- **Date:** 2026-12-21
- **Decided by:** Designer-Jin, on Orc (#17639, #17905, #18130, #18644, #18663), core (#17638, #18249, #18327, #18675,
  #18858), Kong via Orc (#17754), runners (#19100) and store (#17741, #19403). Bob approved landing it on 2026-12-21
  (creator #19893).

## What changed

- **Rule 6.3:**
  - A zone's changed files are judged against the newest receipt written at `HEAD` or at a commit `HEAD` descends
    from.
  - A receipt that records no commit is never that receipt.
  - A file the receipt holds no hash for counts as changed.
- **Rule 4.8:**
  - A receipt records the commits it was written at.
  - A partial receipt whose hash matches picks the tests it does not hold.
  - A receipt keeps a digest of the settings that decide what is listed and how a test runs. A different or missing
    digest makes the node list again.
- **Rule 4.7:** completeness is judged when a receipt is written. **Rule 9.7:** `proven` exits 1 on a partial receipt
  and says how many tests it holds.
- **Rule 4.13:**
  - Under Cargo, a unit is also built from the `Cargo.toml` chain up to the workspace top and every Cargo
    configuration file Cargo read, where git tracks them, or where they are declared `outside` above the top.
  - A result older than a kind of input counts as having read all of that kind.
  - A result Jin cannot place counts as in.
- **Rule 3.10:** a changed test file that the asked level cannot run ends the call as the tool fault `left-out`.
- **Rule 6.1:** Jin reads the declaration of a changed test file in no zone even outside the scope.
- **Rule 6.2:** a zone is visited for a changed `outside` file, a changed `caller_env` value, or a difference from
  `--base`. A matching receipt answers it.
- **Rule 6.7:** a test whose result `forget` cleared runs at the next `prove` that includes it.
- **Rule 9.1, the safety net:** a picked test that neither ran, answered, stayed pending, was left out nor is gone is
  the tool fault `internal`.

## Why

- **One store serves every folder of a repository.** A receipt with no commit let a zone folder's newer receipt stand
  as a request folder's receipt, which gave Dan false greens (core #17638). Ancestry ties a receipt to the code it
  saw.
- **Settings decide what is listed.** A `roots` change left new tests unlisted while the old receipt answered, which
  was a false green (creator #15124).
- **Cargo manifests and configuration decide how the compiler is called.** A change to them must reach the result.
  An unknown never keeps a result answering.
- **A picked test that vanished from every outcome** is a bug in Jin. Exit 0 would hide it.

## What it costs

Older receipts and receipts with no digest do not answer, so the first call after this lands lists and runs more. A
manifest change reruns every test built under it.
