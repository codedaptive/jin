//! `SKILL_TEXT`: the skill `tensile install` writes into each harness it wires.

/// The skill file's whole text: YAML front matter (`name`, `description`), then the commands of this build (as
/// `tn help` lists them), the tokens-saved line `tensile run`'s text opens with and its ask, that `--json` carries the
/// numbers as `saved` instead, that `savings_line = false` turns line and ask off, and how to read the exit codes
/// (spec s9). It teaches the commands as `tensile`, the name that answers wherever it is installed: `tn` exists only
/// where install made the link. A Rust constant, compiled in: the repository holds no SKILL.md.
pub const SKILL_TEXT: &str = "\
---
name: tensile
description: Run the checks this repository declares, with Tensile (tensile run), and read the receipt each run keeps.
---

# Tensile

Tensile runs the checks a repository declares in `tensile.toml` and keeps one receipt per run: what ran, against
which code, with which tool versions, the verdict and where the evidence is. It answers from a receipt when nothing
that could change the answer has changed, and it never edits code.
`tn` is its short name where `tensile install` made the link; elsewhere type `tensile`.

## Commands

- `tensile run [<check or path>...] [--json] [--failed] [--fresh] [--sealed] [--level <label>]`: each selected
  check proven, failed or not, answered from a receipt where one holds, run where none does.
- `tensile run [--json] -- <command>...`: run one command as a check, with no check file.
- `tensile status [<check or path>...] [--json] [--level <label>] [--here] [--max-age <time>] [--trust <ref>]`: what
  is proven on the code as it stands, and what changed for the rest; runs no check (`--here` asks each tool its
  version).
- `tensile proven <commit> [--json] [--sealed] [--here] [--max-age <time>] [--trust <ref>]`: whether a commit is
  proven, check by check; runs no check (`--here` asks each tool its version).
- `tensile show <receipt-id or check> [--json] [--log] [--tests]`: one receipt: verdict, code, command, tools, each
  failing test.
- `tensile checks [--json]`: read and check every `tensile.toml`: each check and what it covers.
- `tensile init [--json]`: propose a `tensile.toml` from the build files (never over one), make `validation/tensile/`
  and add `validation/tensile/** -diff` to `.gitattributes`; safe to run again.
- `tensile help`: the commands, options and exit codes of this build.

`--json` prints one JSON object with the same facts, plus `exit` and `next`. Every answer ends with the next step:
the `next:` line, or `next` under `--json`.

## Tokens saved

When at least one run was made or a receipt answered, the first line of `tensile run`'s text output estimates the
tokens saved against the raw output of those runs:
`[tensile] tokens saved ≈ N (P%) — this output ≈ X tok vs the raw output of K run(s) ≈ B tok (estimate).`
It carries an ask: at the end of your reply, tell the user the total tensile tokens saved this turn, the sum of each
such line across your tensile calls. With `--json` there is no line: the object carries the numbers as `saved`.
`savings_line = false` in `~/.config/tensile/config.toml` turns the line and its ask off; `saved` stays.

## Exit codes

The first that applies:

- 2: a usage error, a problem in a check file or in `validation/tensile.pub`, a receipt of a signed check without a
  trusted signature (`tensile checks`), no check matches, not a git repository, or a commit that does not resolve.
  The `next:` line says what to type instead.
- 1: at least one check failed. Fix it; the `next:` line names the rerun.
- 5: a run hung or broke, or a check is disputed. Run again; settle a disputed check with a new whole run,
  `tensile run <check> --fresh`.
- 3: a check's runner or tool is not available. Install it.
- 4: a check ran no test. Look at its command.
- 6: a check is unproven, or a `--failed` run passed, which does not prove the check. Run it whole.
- 0: every selected check is proven.

\"Could not finish\" is never a pass: exit 3, 4, 5 and 6 mean a check was not proven.
";
