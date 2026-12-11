# Changelog

All notable changes to Code Chi Jin are recorded here. Versions are `MAJOR.MINOR.PATCH`.

## 0.5.8 — 2026-12-11

- A check may name caller variables in `caller_env`. Each value is recorded in the receipt as a short hash (a variable
  that is unset is recorded as `null`), and a run with another value runs again instead of reusing the receipt. The
  reply names each variable that differs and never prints a value. `--anywhere` widens to any values, `ccjin proven`
  does not look at them, and `ccjin reproduce` passes them through. A name that is also in `env`, is empty or holds `=`
  is refused.
- Every run carries a run token: `CCJIN_RUN_TOKEN` holds the path of a file Jin makes for the run and removes when it
  ends, so a test can check that Jin started it. It is refused in `env` and `caller_env`.
- Dependencies: `serde_json` 1.0.157 and `serde` 1.0.230.

## 0.5.7 — 2026-12-11

- Windows: the place of a failing test is written with `/`, and `vitest` and `yarn` run there. The store index is
  written only when an entry changes, so an answer from a receipt writes nothing under `.jin/`.
- A next step's paths are quoted for `sh`. The fix for a cone sparse checkout names folders and adds `--skip-checks`.
- `ccwuji` is given `--` before a path that starts with `--`.

## 0.5.6 — 2026-12-11

- `ccjin learn` on macOS makes a `cargo` check's second run itself when the first one linked: the linker
  (`/usr/bin/cc`) cannot be watched, and with nothing left to build the second run is seen whole. `ccjin init` learns
  the same way, and the fix for a program under `/usr/bin`, `/bin`, `/sbin` or `/System` names those folders.
- A next step's commands quote every path and id for `sh`. A path or id that starts with `-` is written so that no
  command reads it as an option, and a check id may not start with `-`.
- The earlier test list that a run is compared with, and `--failed`, use the latest receipt of this platform only.
- The scrub takes out only the token or key it finds, not the word around it, so a name and the `=` in front of a key
  stay readable.
- Windows: fixes to the store and to the tests that run there.

## 0.5.5 — 2026-12-10

- The tokens-saved line is off by default and is a plain string with no request to the agent. Switch it on with
  `savings_line = true` in `~/.config/ccjin/config.toml`, `CCJIN_TOKENS_SAVED=1`, or a Code Chi session
  (`CODETEAM_SESSION`); `CCJIN_TOKENS_SAVED=0` keeps it off. The saving is recorded whichever way the switch is set,
  and `ccjin stats` reports the estimate in total and for each repository.
- A MOOT-aware mode, off by default (`moot = true` or `CCJIN_MOOT`): when MOOT is installed, Jin files its runs,
  flaky tests and reruns, and a daily trend, there. Nothing changes without MOOT, and the output is the same with the
  mode on.
- A check file that git does not track is named, with `git add <path>` as the next step. A next step's paths are written
  as they work from the folder `ccjin` ran in, and the fix for a sparse checkout that leaves a check file out works in
  non-cone mode.
- `ccjin run`, `learn` and `status` name the word no check matches. `reproduce` suggests `--at HEAD` only where HEAD has
  a `jin.toml`. One flaky check is counted in the summary line. `ccjin install` keeps the link the curl installer made,
  and the skill lists every verb.
- "covered code changed during the run" names the covered paths that changed (the first three in byte order, then how
  many more).
- Both installers end with `ccjin init` as the next step. `install.ps1` refuses an archive member that is absolute or
  climbs out with `..`, as `install.sh` does. In the release workflow, macOS signing runs in its own job in the
  `release` environment, and the macOS build holds no secrets.
- A folder that does not exist or is not a folder gives "not a git repository" (exit 2) where it gave `broken`, from
  ccvcslib v0.7.2.

## 0.5.4 — 2026-12-10

- Every run's output is read for the operating system's own full-disk and full-quota lines (including Windows'
  "There is not enough space on the disk" and its storage-quota error), a command check included. Such a line makes the
  check `broken`, and it outranks exit 126/127 and a run that was stopped as hung or killed.
- A run's log that could not be read is `broken`, however the run ended, a run Jin stopped included. A go module lookup
  that go's own words call the code's is still the code's, so exit 126/127 for it is read by its exit.
- `ccjin show` also lists what a receipt's cover takes in beside its paths: the `also` files, the file the run starts and
  the runner's pin files, in text and in `--json`. Receipts already written show them too.
- Version control questions come from ccvcslib v0.7.1, which masks passwords in URLs in git's error text and in the
  notice about a stuck git.

## 0.5.3 — 2026-12-09

- A check whose program cannot be executed is no longer a failure of your code. A program that is missing (exit 127,
  or cargo's "could not execute process") makes the check `not available`, naming the program. A program that is in the
  repository but not executable, or exits 126 for a reason such as a permission, a format or a missing `#!` interpreter,
  makes it `broken`, with the reason. Neither says anything about the code.
- Go checks read go's module lookups by go's own words: a failed fetch, a failed `git ls-remote` and the checksum
  database are `broken`; a module version that is not there on a pinned module is the code's.
- Version control questions come from ccvcslib v0.7.0.
- The release workflow runs every job that reads a signing secret in the `release` environment.

## 0.5.2 — 2026-12-09

- A receipt records the outside inputs its check declares. Receipts written by 0.4.0 and 0.5.1 never did, so a check
  with an outside input never answered from a receipt; each such check runs once more on 0.5.2, then answers. A run
  reads the outside inputs once for the checks it answers from receipts.
- `ccjin init` writes `validation/jin/** -diff merge=binary` to `.gitattributes`, in place of an older
  `validation/jin/** -diff` line. A rename/rename conflict on a receipt is settled by keeping both new receipts.
- A file under `validation/jin/` that is not a receipt makes only its own check unproven, and `ccjin run` skips that
  check with exit 2. Every other check answers as usual.

## 0.5.1 — 2026-12-08

- `install.sh` on macOS checks a notarized binary with `spctl --assess --type open --context
  context:primary-signature`; the old check rejected every command-line binary and stopped the install.

## 0.5.0 — 2026-12-08

**Built packages.** A `v*` tag now builds `ccjin` for macOS (Apple silicon and Intel), Linux (x86_64 and arm64) and
Windows (x64 and arm64) on GitHub. Install by `install.sh`, by Homebrew (`brew install codedaptive/codechi/ccjin`) or
by `install.ps1`; each checks the download against the release's `checksums.txt`, which is signed with minisign. The
macOS binary is signed and notarized, and the Windows one is signed.

- `ccjin learn` runs each selected check once under Jin's own tracer and reports each tracked file the run read that
  the check's cover leaves out, with the `also` line that adds it. `ccjin init` makes a learning run of each check it
  proposes; `--no-learn` skips it.
- A check whose test failed and then passed when rerun is `flaky`, with its own exit code, 7. It is not proven unless
  the check sets `flaky_ok = true` or the call adds `--flaky-ok`.
- A receipt answers only for the same code, the same check definition, this machine's platform and its tool versions;
  `--anywhere` widens one call, and `platforms` names where a check must be proven.
- `ccjin stats` reports what `ccjin run` did on the machine: calls, checks run and answered, time spent and saved.
  `ccjin clean` removes the store's old logs and moved results files.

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
