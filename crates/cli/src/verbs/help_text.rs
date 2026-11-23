//! help_text: what `tn help` prints.

/// The verbs of this build and their options, what this build does not have, the exit codes (spec s9), the
/// tokens-saved paragraph (s16), and a next step as the last line.
pub fn help_text() -> &'static str {
    "tn: Tensile runs the checks a repository declares and keeps one receipt per run.

usage:
  tn run [<check or path>...] [--json] [--failed] [--fresh] [--sealed] [--live] [--level <label>]
  tn run [--json] -- <command>...
  tn status [<check or path>...] [--json] [--level <label>] [--here] [--max-age <time>] [--trust <ref>]
  tn proven <commit> [--json] [--sealed] [--here] [--max-age <time>] [--trust <ref>]
  tn show <receipt-id or check> [--json] [--log] [--tests]
  tn checks [--json]
  tn init [--json]
  tn install [--no-place] [--short-name] [--target claude,codex,cursor] [--mode skill] [--location local] [-y] [--json]
  tn uninstall [--json]
  tn reproduce <receipt> [--at <commit>] [--tolerance <p>%] [--json]
  tn reproduce --check <id> --at <commit> --claim <name>=<value> [--tolerance <p>%] [--json]
  tn help
  tn --version

verbs:
  run        each selected check proven, failed or not: answered from a receipt where one holds, run where none does
  status     what is proven on the code as it stands, and what changed for the rest; runs no check (--here asks each tool its version)
  proven     whether a commit is proven, check by check, from the commit's own receipts; runs no check (--here asks each tool its version)
  show       one receipt: verdict, code, command, platform, tools, each failing test; starts nothing
  checks     reads and checks every tensile.toml: each check and what it covers
  init       proposes a tensile.toml from the build files (never over one), makes validation/tensile/, adds its line to .gitattributes
  install    places tensile in ~/.local/bin, links tn to it unless another program owns tn, offers the agent skill
  uninstall  removes exactly what install placed; receipts are never touched
  reproduce  runs a receipt's check again at its commit in a clean checkout, or a check against a claimed number,
             and says whether the numbers agree within the tolerance; writes a receipt saying what it repeated

this build:
  tn run answers, for declared checks and for -- <command>.
  tn status and tn checks answer.
  tn init answers.
  tn proven answers at any commit, read from the commit alone; the trusted keys of signed checks are read at
  the trusted ref (--trust, else main).
  tn show answers by receipt id or by check.
  tn run accepts --live, but this build passes no run output through.
  tn install and tn uninstall answer.
  tn reproduce answers, for a receipt and for a claim at a commit.
  tensile is the same program as tn and answers every verb, where tn is not linked.
  clean is not in this build.
  It answers exit 2, \"tn clean is not in this build\".

options:
  --json           one JSON object with the same facts, plus exit and next
  --failed         run only the tests that failed last time
  --fresh          run even where a receipt would answer
  --sealed         run in a clean checkout of exactly the code that was hashed (proven: count only sealed runs)
  --live           also pass the run's output through, for a person watching
  --level <label>  select the checks of one level
  --here           status, proven: count only receipts made on this machine's platform with its tool versions
  --max-age <time> status, proven: count a fresh check's receipt no older than <time>, e.g. 1h (s, m, h, d)
  --trust <ref>    status, proven: trust the keys in validation/tensile.pub at <ref> for signed checks (default main)
  --tolerance <p>% reproduce: how far a number may move from the first and still agree (default 10%)
  --at <commit>    reproduce: run a receipt's check at <commit>, which must hold the receipt's covered code
  --log            show: print the receipt's whole output, where its log is on this machine
  --tests          show: list the receipt's tests, one entry per test the tool reports
  -- <command>     run one command as a check, with no check file

exit codes (the first that applies):
  2  usage error, a problem in a check file or in validation/tensile.pub, a receipt of a signed check without a
     trusted signature (tn checks), no check matches, not a git repository, a commit that does not resolve, a check
     file tn init cannot propose (a build file it cannot resolve, or a clash with a check file)
  1  at least one check failed
  5  a run hung or broke, a check is disputed, install could not write, or init could not read or write
  3  a check's runner or tool is not available
  4  a check ran no test
  6  a check is unproven, or a --failed run passed, which does not prove the check
  0  every selected check is proven

tokens saved:
  When at least one run was made or a receipt answered, the text output of tn run opens with an estimate of the
  tokens saved against the raw output of those runs, at characters / 4. It is an upper bound: the saving against
  reading that output whole. savings_line = false in ~/.config/tensile/config.toml turns the line and its ask
  off; saved in --json stays. A tn run call appends one line to ~/.local/state/tensile/savings.jsonl when at
  least one run was made or a receipt answered, and the exit is not 2.

next: tn checks
"
}
