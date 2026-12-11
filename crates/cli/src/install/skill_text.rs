//! `SKILL_TEXT`: the skill `ccjin install` writes into each harness it wires.

/// The skill file's whole text: YAML front matter (`name`, `description`), then the commands of this build (as
/// `ccjin help` lists them, every verb and option, with the .gitattributes line `ccjin init` writes), how to
/// resolve a rename/rename conflict on a receipt (keep both new receipts), when a saving counts (once per receipt per
/// session, or per working folder with no `CODETEAM_SESSION`; at most 8 checks a call), that it is recorded in
/// `saved` and the savings log whatever the switch says, the tokens-saved line `ccjin run`'s text opens with where it
/// is switched on (`savings_line = true`, `CCJIN_TOKENS_SAVED`, a session; off by default), MOOT-aware mode
/// (`moot = true`, `CCJIN_MOOT`, filing through `mootx01`), and how to read the exit codes (spec s9).
/// A Rust constant, compiled in: the repository holds no SKILL.md.
pub const SKILL_TEXT: &str = "\
---
name: ccjin
description: Run the checks this repository declares, with ccjin (ccjin run), and read the receipt each run keeps.
---

# ccjin

ccjin runs the checks a repository declares in `jin.toml` and keeps one receipt per run: what ran, against
which code, with which tool versions, the verdict and where the evidence is. It answers from a receipt when nothing
that could change the answer has changed, and it never edits code.

## Commands

- `ccjin run [<check or path>...] [--json] [--failed] [--fresh] [--sealed] [--live] [--level <label>]
  [--anywhere] [--flaky-ok]`: each selected check proven, failed or not, answered from a receipt where one holds,
  run where none does. Only a receipt made on this machine's platform with its tool versions answers, and only
  where each variable the check names in `caller_env` has the value the receipt recorded (or is unset as it was),
  unless `--anywhere`. `--flaky-ok` counts a `flaky` check as proven for this call. `--live` also passes the run's
  output through, for a person watching.
- `ccjin run [--json] -- <command>...`: run one command as a check, with no check file.
- `ccjin status [<check or path>...] [--json] [--level <label>] [--anywhere] [--flaky-ok] [--max-age <time>]`:
  what is proven on the code as it stands, and what changed for the rest; runs no check, and asks each tool its
  version. The same receipts answer as for `ccjin run`; a check whose `caller_env` values differ from its receipt's
  is unproven, unless `--anywhere`.
- `ccjin proven <commit> [--json] [--sealed] [--here] [--flaky-ok] [--max-age <time>]`: whether a commit is
  proven, check by check; runs no check (`--here` asks each tool its version).
- `ccjin show <receipt-id or check> [--json] [--log] [--tests] [--anywhere]`: one receipt: verdict, code,
  command, tools, each failing test.
- `ccjin checks [--json]`: read and check every `jin.toml`: each check and what it covers.
- `ccjin init [--json] [--no-learn]`: propose a `jin.toml` from the build files (never over one), make
  `validation/jin/` and put `validation/jin/** -diff merge=binary` in `.gitattributes` (replacing an earlier
  `validation/jin/** -diff` line); safe to run again. It makes a learning run of each check it proposes, unless
  `--no-learn`.
- `ccjin learn [<check or path>...] [--json]`: run each selected check once under Jin's tracer, and on macOS a
  cargo build that linked once more, and report each tracked path it read that its cover leaves out, with the also
  line; writes no receipt.
- `ccjin reproduce <receipt> [--at <commit>] [--tolerance <p>%] [--json]`: run a receipt's check again at its
  commit in a clean checkout, or at `--at <commit>`, which must hold the receipt's covered code.
- `ccjin reproduce --check <id> --at <commit> --claim <name>=<value> [--tolerance <p>%] [--json]`: run a check
  at a commit against a claimed number. The receipt form says whether the verdicts agree, and for a `measure` check
  whether its numbers agree within the tolerance (how far a number may move from the first, 10% unless told); the
  claim form says whether the number agrees within it. Both write a receipt saying what they repeated.
- `ccjin stats [--since <time>] [--json]`: what `ccjin run` did on this machine since `<time>` (7d unless told):
  calls, checks run and answered from a receipt, time spent running and time saved, and the tokens saved (an
  estimate); starts no check.
- `ccjin clean [--older-than <time>] [--json]`: remove the store's logs and moved results files older than
  `<time>` (30d unless told); receipts are kept.
- `ccjin install [--no-place] [--target claude,codex,cursor] [--mode skill] [--location local] [-y] [--json]`:
  place ccjin in `~/.local/bin` and offer the agent skill.
- `ccjin uninstall [--json]`: remove exactly what install placed; receipts are never touched.
- `ccjin help`: the commands, options and exit codes of this build.

`--json` prints one JSON object with the same facts, plus `exit` and `next`. Every answer ends with the next step:
the `next:` line, or `next` under `--json`.

A rename/rename conflict on a receipt under `validation/jin/` after a merge is resolved by keeping both new
receipts, each with the text its own side wrote, and leaving out the one both replaced.

## Tokens saved

ccjin counts a saving for each `ccjin run` call that answers or runs a check, in a session or not. A receipt counts
once per session (`CODETEAM_SESSION`), or once per working folder where no session is set; a new run or a new
receipt counts again. At most 8 checks count per call. The saving is recorded whatever the switch below says: as
`saved` in `--json`, and as one line in the savings log, which `ccjin stats` reads.

The tokens-saved line is off by default. Switched on, the first line of `ccjin run`'s text output estimates the
tokens saved against the raw output of those checks' runs:
`[ccjin] tokens saved ≈ N (P%) — this output ≈ X tok vs the raw output of K run(s) ≈ B tok (estimate)`
`savings_line = true` in `~/.config/ccjin/config.toml` switches it on. `CCJIN_TOKENS_SAVED=1` switches it on for
one call and `CCJIN_TOKENS_SAVED=0` off, whatever the file says; any other value counts as unset. A
`CODETEAM_SESSION` set and not empty switches it on too, unless the file or the variable says off. A config file
ccjin ignores leaves it off unless `CCJIN_TOKENS_SAVED=1`. There is no line when no check counts, at exit 2 with no
check run or answered, or under `--json`.

## MOOT-aware mode

`moot = true` in `~/.config/ccjin/config.toml` (or `CCJIN_MOOT=1` for one call; `CCJIN_MOOT=0` turns it off) files what
`ccjin run`, `ccjin learn` and `ccjin reproduce` met (flaky, broken, hung, not available and disputed checks, reruns,
cover gaps and unwatched programs, a reproduce that did not reproduce) into MOOT through `mootx01` on the `PATH`, after
the answer is written. The output, `--json` and exit codes do not change.

## Exit codes

The first that applies:

- 2: a usage error, a problem in a check file, no check matches, not a git repository, or a commit that does not
  resolve.
  The `next:` line says what to type instead.
- 1: at least one check failed. Fix it; the `next:` line names the rerun.
- 5: a run hung or broke, or a check is disputed. Run again; settle a disputed check with a new whole run,
  `ccjin run <check> --fresh`.
- 3: a check's runner or tool is not available. Install it.
- 4: a check ran no test. Look at its command.
- 7: a check is `flaky`, and flaky does not count for it: a test passed only when run again. See
  `ccjin show <check>`; fix it, or count it with `--flaky-ok`.
- 6: a check is unproven, or a `--failed` run passed, which does not prove the check. Run it whole.
- 0: every selected check is proven, or `flaky` where flaky counts for it.

\"Could not finish\" is never a pass: exit 3, 4, 5, 6 and 7 mean a check was not proven.
";
