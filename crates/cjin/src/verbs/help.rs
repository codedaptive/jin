
pub(crate) const USAGE: &str = "usage: cjin <verb> [options]; cjin <verb> --help says more about one verb.
       cjin prove --level <word> [--zone <name>] [--base <rev>] [--plan] [--include-ignored] [--within <time>] [--jobs <n>] [--json]
       cjin prove --level <word> --full --because <reason> [--zone <name>] [--include-ignored] [--within <time>] [--jobs <n>] [--json]
       cjin proven --level <word> [--zone <name>] [--json]
       cjin tests-for <file>... [--level <word>] [--json]
       cjin forget <test> --because <reason>
       cjin new-test <path> --level <word> [--print]
       cjin init [--undeclared]
       cjin show [<result id>]
       cjin prune [--json]
       cjin --version
       cjin --help";

pub(crate) fn help(verb: &str) -> Option<&'static str> {
    Some(match verb {
        "prove" => "cjin prove --level <word> [options]: runs the tests a change needs, up to that level and every level below
it in jin.toml's levels, in each zone the change touches, and says which tests it did not run and why.
  --level <word>      the level to prove up to (one of jin.toml's levels); required.
  --zone <name>       only that zone of jin.toml.
  --base <rev>        what the change is taken against where a zone has no receipt. The default is the merge-base
                      with the upstream branch. With no upstream, use the fork point from develop, then
                      origin/develop if needed, or HEAD if neither shares history with HEAD.
  --within <time>     the caller's bound on this call (150s, 10m, 1h30m), counted from its start, in force before
                      anything is read: listing, Ting and builds stop at it; no test file is launched after it, and
                      after the first launch none whose stored durations need more than is left; a file's run
                      still going at it is stopped, and keeps the tests that ended. Exit 5 says to repeat the same
                      command.
  --jobs <n>          how many test files run at once (default 1).
  --include-ignored   pick the tests the tool marks ignored as well (Cargo's #[ignore]).
  --plan              say what would run and why; run, build and write nothing.
  --full --because <reason>
                      every test of every zone (or of the one --zone names), asked for by a person.
  --json              the report as JSON.
Exit: 0 proven, 1 a test failed, errored or is disputed,
4 a tool fault (its last line names the reason and the slower path),
5 tests are left to run: --within, or a stop signal (Ctrl-C, SIGTERM, SIGHUP), ended the call (repeat the same command).",
        "proven" => "cjin proven --level <word> [--zone <name>] [--json]: says, from the stored receipts and results, whether each
zone and the repository hold at that level for the code now (git says what changed, Ting what it reaches). Runs,
builds and writes nothing.",
        "tests-for" => "cjin tests-for <file>... [--level <word>] [--json]: the tests whose stored results were recorded with each
file at its bytes now (they read it, or were built from it), with the newest outcome of each. Runs, builds and writes nothing.
Jin reads each test file's declared level from the file itself, its codechi:test line before any code.
It leaves out and counts tests whose files it has not stored.
  --level <word>      only tests at or below that level, by the level each test file declares. A test written
                      in product code defaults to the lowest level. If a test file declares no level, a word not in
                      jin.toml's levels, or a zone level outside any zone, its tests take the levels its place
                      allows: its zone's lowest level and the repository's lowest level above the zones.
                      Outside a zone, only the latter applies.
  --json              each test carries level, its lowest level as one word, and levels, every level it is of,
                      lowest first.",
        "forget" => "cjin forget <test> --because <reason>: clears a stored error or dispute of one test, so the next proof
runs it. A pass or a plain failure is never cleared.",
        "new-test" => "cjin new-test <path> --level <word> [--print]: creates a new test file holding only the line that
declares its level, in its language's comment form, and says what remains to do. The line stays on the first lines
of the file, before any code (an attribute such as #![cfg(unix)] is code). --print shows the line and where
the file would belong, and creates nothing. An existing file is never changed.",
        "init" => "cjin init [--undeclared]: writes jin.toml when there is none (the levels and the runners it finds: a Cargo
workspace, a Python project, a Swift package); drafts the zone map when it declares none (one zone per build unit),
writes levels = [\"zut\", \"zit\", \"rit\"] when it lists none, and prints the map, how far each zone reaches into
another, and the steps that finish the map. A map or runner table that exists is never changed: the paths to add are
printed. A failed init writes nothing. What it costs: every runner lists its tests, so a Cargo package's test
targets are built (untraced, no examples, no doctests) and a Swift package's whole test build runs (SwiftPM builds
every test target of a package). Then Ting is asked one question per zone; when init places test files in zones it just
drafted, it asks those questions again, and new ones only for the folders placement added. With --undeclared, Ting is
also asked a few questions per bit of the largest zone. Before each pass, init says the most calls that pass makes to
Ting, and keeps to it. A line on standard error says each stage and, at least every 30 s, that it goes on.
  --undeclared        print only the test files the runners list tests in that declare no level, one per line as
                      <path>, a tab, and the line it needs; change nothing. Each line goes on the first lines of its
                      file, before any code (an attribute such as #![cfg(unix)] is code): a declaration written
                      after code is not read.",
        "show" => "cjin show [<result id>]: with no id, the stored findings of this repository, oldest first, and calls with no recorded end; with a result id a report printed, the output Jin stored with that result.",
        "prune" => "cjin prune [--json]: removes what the store no longer needs to keep, for the whole store at once,
with no time limit, and runs no test; then compacts the store's file so it shrinks on disk.
While it runs, a call that only reads the store goes on;
a write that meets the prune's hold waits once, then stops as store-not-ready: a prune is running. Prints how many
results, receipts and outputs it removed and the store's size before and after; a compaction refused or failed is
said with its reason, and the space removed stays inside the file for reuse.
  --json              the same facts as JSON.
Exit: 0 pruned, 4 a tool fault (store-not-ready: a store it cannot open or use, or git did not name the live folders
and branches, so nothing was removed), 5 a stop signal ended the call.",
        _ => return None,
    })
}

/// Whether `args` ask for help.
pub(crate) fn asks(args: &[String]) -> bool {
    args.iter().any(|arg| arg == "--help" || arg == "-h")
}
