# Changelog

All notable changes to Code Chi Jin are recorded here. Versions are `MAJOR.MINOR.PATCH`.

## 0.4.0 — 2026-12-02

**The first public release.**

- `ccjin run <path>` and `ccjin status <path>` select the checks declared at or under the path and the checks whose
  cover takes in a file at or under it. A check with no `covers` is selected by a path only when it is declared at
  or under that path.
- A `"package"` cover leaves out the repository's top `jin.toml`.
- `ccjin run` refuses, with exit 2, a check that covers a path a sparse checkout left out of the folder, and names
  the command that brings the path in.
- `ccjin proven <commit>` reads the commit's files once, so a commit with many checks answers in seconds.
- A run through a launcher is read as a plain run is, with every test named and a failed test rerun alone:
  `poetry`, `pipenv`, `pdm`, `hatch` and `rye` for pytest (name `runner = "pytest"`), `yarn` and `bun` for vitest.
- A test that fails is rerun once; one that then passes is recorded as flaky in the receipt.
- A run past its time limit is reported as hung, with the limit named. A busy, silent process is no longer judged
  hung under load.
- `ccjin run` can open with an estimate of the tokens saved against reading the raw output; `savings_line = false`
  in `~/.config/ccjin/config.toml` turns it off.
- Receipts record durations; an unmeasured time is null.
