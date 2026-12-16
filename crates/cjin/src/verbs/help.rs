//! What each verb does and takes (ruling 67): `cjin --help` and `cjin <verb> --help`.

/// Every verb with every option it takes.
pub(crate) const USAGE: &str = "usage: cjin <verb> [options]; cjin <verb> --help says more about one verb.
       cjin prove --level <word> [--zone <name>] [--base <rev>] [--within <time>] [--jobs <n>] [--plan] [--json]
       cjin prove --level <word> --full --because <reason> [--zone <name>] [--within <time>] [--jobs <n>] [--json]
       cjin proven --level <word> [--zone <name>] [--json]
       cjin tests-for <file>... [--json]
       cjin forget <test> --because <reason>
       cjin new-test <path> --level <word> [--print]
       cjin init [--undeclared]
       cjin show
       cjin --version
       cjin --help";

/// The help of `verb`, or None for a verb Jin does not have.
pub(crate) fn help(verb: &str) -> Option<&'static str> {
    Some(match verb {
        "prove" => "cjin prove --level <word> [options]: runs the tests a change needs, up to that level and every level below
it in jin.toml's levels, in each zone the change touches, and says which tests it did not run and why.
  --level <word>      the level to prove up to (one of jin.toml's levels); required.
  --zone <name>       only that zone of jin.toml.
  --base <rev>        what the change is taken against where a zone has no receipt; the merge-base with the
                      upstream branch, or HEAD when there is none.
  --within <time>     the caller's bound on this call (150s, 10m, 1h30m), counted from its start: no test file is
                      launched after it; a file already running finishes. Exit 5 says to repeat the same command.
  --jobs <n>          how many test files run at once (default 1).
  --plan              say what would run and why; run, build and write nothing.
  --full --because <reason>
                      every test of every zone (or of the one --zone names), asked for by a person.
  --json              the report as JSON.
Exit: 0 proven, 1 a test failed, errored or is disputed, 3 refused (the message names the fix), 4 Jin cannot run,
5 tests are left to run (repeat the same command).",
        "proven" => "cjin proven --level <word> [--zone <name>] [--json]: says, from the receipts alone, whether each zone and
the repository hold at that level. Runs, builds and writes nothing.",
        "tests-for" => "cjin tests-for <file>... [--json]: the test files Ting says each file reaches, with their levels.",
        "forget" => "cjin forget <test> --because <reason>: clears a stored error or dispute of one test, so the next proof
runs it. A pass or a plain failure is never cleared.",
        "new-test" => "cjin new-test <path> --level <word> [--print]: creates a new test file holding only the line that
declares its level, in its language's comment form, and says what remains to do. --print shows the line and where
the file would belong, and creates nothing. An existing file is never changed.",
        "init" => "cjin init [--undeclared]: drafts the zone map in jin.toml when it declares none (one zone per build unit),
writes levels = [\"zut\", \"zit\", \"rit\"] when it lists none, and prints the map, how far each zone reaches into
another, and the steps that finish the map. A map that exists is never changed: the paths to add are printed.
  --undeclared        print only the test files the runners list tests in that declare no level, one per line as
                      <path>, a tab, and the line it needs; change nothing.",
        "show" => "cjin show: the stored findings of this repository, oldest first.",
        _ => return None,
    })
}

/// Whether `args` ask for help.
pub(crate) fn asks(args: &[String]) -> bool {
    args.iter().any(|arg| arg == "--help" || arg == "-h")
}
