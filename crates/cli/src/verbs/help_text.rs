//! help_text: what `ccjin help` prints.

/// The verbs of this build and their options, which verbs answer in this build, the exit codes (spec s9) and those of
/// ccjin learn (s8), the tokens-saved paragraph with the record of runs that ccjin stats reads (s16), and a next step
/// as the last line.
pub fn help_text() -> &'static str {
    "ccjin runs the checks a repository declares and keeps one receipt per run.

usage:
  ccjin run [<check or path>...] [--json] [--failed] [--fresh] [--sealed] [--live] [--level <label>] [--anywhere] \
            [--flaky-ok]
  ccjin run [--json] -- <command>...
  ccjin status [<check or path>...] [--json] [--level <label>] [--anywhere] [--flaky-ok] [--max-age <time>]
  ccjin proven <commit> [--json] [--sealed] [--here] [--flaky-ok] [--max-age <time>]
  ccjin show <receipt-id or check> [--json] [--log] [--tests] [--anywhere]
  ccjin checks [--json]
  ccjin init [--json] [--no-learn]
  ccjin learn [<check or path>...] [--json]
  ccjin install [--no-place] [--target claude,codex,cursor] [--mode skill] [--location local] [-y] [--json]
  ccjin uninstall [--json]
  ccjin reproduce <receipt> [--at <commit>] [--tolerance <p>%] [--json]
  ccjin reproduce --check <id> --at <commit> --claim <name>=<value> [--tolerance <p>%] [--json]
  ccjin stats [--since <time>] [--json]
  ccjin clean [--older-than <time>] [--json]
  ccjin help
  ccjin --version

verbs:
  run        each selected check proven, failed or not: answered from a receipt where one holds, run where none does
  status     what is proven on the code as it stands, and what changed for the rest; runs no check; \
             asks each tool its version
  proven     whether a commit is proven, check by check, from the commit's own receipts; runs no check \
             (--here asks each tool its version)
  show       one receipt: verdict, code, command, platform, tools, each failing test; starts nothing
  checks     reads and checks every jin.toml: each check and what it covers
  init       proposes a jin.toml from the build files (never over one), makes validation/jin/, \
             puts its line in .gitattributes
  learn      runs each selected check once under Jin's tracer and reports each tracked path it read \
             that its cover leaves out, with the also line; writes no receipt
  install    places ccjin in ~/.local/bin and offers the agent skill
  uninstall  removes exactly what install placed; receipts are never touched
  reproduce  runs a receipt's check again at its commit in a clean checkout, or a check against a claimed number,
             and says whether the numbers agree within the tolerance; writes a receipt saying what it repeated
  stats      what ccjin run did on this machine: calls, checks run and answered, time spent and saved; starts no check
  clean      removes the store's logs and moved results files older than an age (30d unless told); receipts are kept

this build:
  ccjin run answers, for declared checks and for -- <command>.
  ccjin status and ccjin checks answer.
  ccjin init answers.
  ccjin learn answers. ccjin init makes a learning run of each check it proposes, unless --no-learn.
  ccjin proven answers at any commit, read from the commit alone.
  ccjin show answers by receipt id or by check.
  ccjin install and ccjin uninstall answer.
  ccjin reproduce answers, for a receipt and for a claim at a commit.
  ccjin stats answers.
  ccjin clean answers.

options:
  --json           one JSON object with the same facts, plus exit and next
  --failed         run only the tests that failed last time
  --fresh          run even where a receipt would answer
  --sealed         run in a clean checkout of exactly the code that was hashed (proven: count only sealed runs)
  --live           also pass the run's output through, for a person watching
  --level <label>  select the checks of one level
  --anywhere       run, status, show: a receipt from any platform and tool versions may answer, its key and build
                   still matching (by default only one made on this machine's platform with its tool versions does)
  --flaky-ok       run, status, proven: count a flaky check as proven for this call
  --here           proven: count only receipts made on this machine's platform with its tool versions; run and
                   status still take it, and it changes nothing there
  --max-age <time> status, proven: count a fresh check's receipt no older than <time>, e.g. 1h (s, m, h, d)
  --tolerance <p>% reproduce: how far a number may move from the first and still agree (default 10%)
  --since <time>   stats: the window's start, 7d unless told, e.g. 1h (s, m, h, d)
  --older-than <time> clean: remove what is older than <time>, 30d unless told, e.g. 7d (s, m, h, d)
  --no-learn       init: make no learning run of the proposed checks
  --at <commit>    reproduce: run a receipt's check at <commit>, which must hold the receipt's covered code
  --log            show: print the receipt's whole output, where its log is on this machine
  --tests          show: list the receipt's tests, one entry per test the tool reports
  -- <command>     run one command as a check, with no check file

exit codes (the first that applies):
  2  usage error, a problem in a check file, no check matches, not a git repository, a commit that does not resolve,
     a check file ccjin init cannot propose (a build file it cannot resolve, or a clash with a check file)
  1  at least one check failed
  5  a run hung or broke, a check is disputed, install could not write, or init could not read or write, \
     or clean could not read the store or remove a file
  3  a check's runner or tool is not available
  4  a check ran no test
  7  a check is flaky, and flaky does not count for it
  6  a check is unproven, or a --failed run passed, which does not prove the check
  0  every selected check is proven, or flaky where flaky counts for it

ccjin learn exits (the first that applies):
  2  no check matches, or a check read a path its cover leaves out
  5  a learning run hung or broke, or its reads cannot be sorted
  3  part of a learning run could not be watched, the tracer cannot start, or a check's tool is not available
  0  every selected check's cover holds what its run read; a check whose tests failed still ran to its end

tokens saved:
  ccjin counts a saving only in a session: CODETEAM_SESSION set and not empty. Without one there is no line, no
  saved in --json and no log line. A receipt counts once per session; a new run or a new receipt counts again. The
  marks of what counted are kept in .jin/credits at the working-copy root. At most 8 checks count per call.
  When at least one check counts, the text output of ccjin run opens with an estimate of the tokens saved against
  the raw output of those checks' runs, at characters / 4. It is an upper bound: the saving against reading that
  output whole. savings_line = false in ~/.config/ccjin/config.toml turns the line and its ask off; saved in
  --json stays. A ccjin run call appends one line to ~/.local/state/ccjin/savings.jsonl when it counted a check
  and the exit is not 2. A ccjin run call that does not exit 2, in a session or not, appends one line to
  ~/.local/state/ccjin/runs.jsonl (on Windows the local application data folder), which ccjin stats reads;
  stats = false in ~/.config/ccjin/config.toml stops it. The file holds local paths and stays on this machine.

next: ccjin checks
"
}
