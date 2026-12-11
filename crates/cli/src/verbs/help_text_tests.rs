use super::help_text;

/// Whether `line` is one whole line of the help.
fn has_line(line: &str) -> bool {
    help_text().lines().any(|l| l == line)
}

#[test]
fn names_each_verb_of_this_build_and_its_options() {
    for token in ["ccjin stats", "--since", "runs.jsonl", "stats = false"] {
        assert!(help_text().contains(token), "help lacks {token}");
    }
    let usage = [
        "  ccjin run [<check or path>...] [--json] [--failed] [--fresh] [--sealed] [--live] [--level <label>] \
         [--anywhere] [--flaky-ok]",
        "  ccjin run [--json] -- <command>...",
        "  ccjin status [<check or path>...] [--json] [--level <label>] [--anywhere] [--flaky-ok] [--max-age <time>]",
        "  ccjin proven <commit> [--json] [--sealed] [--here] [--flaky-ok] [--max-age <time>]",
        "  ccjin show <receipt-id or check> [--json] [--log] [--tests] [--anywhere]",
        "  ccjin checks [--json]",
        "  ccjin init [--json] [--no-learn]",
        "  ccjin learn [<check or path>...] [--json]",
        "  ccjin install [--no-place] [--target claude,codex,cursor] [--mode skill] [--location local] [-y] \
         [--json]",
        "  ccjin uninstall [--json]",
        "  ccjin reproduce <receipt> [--at <commit>] [--tolerance <p>%] [--json]",
        "  ccjin reproduce --check <id> --at <commit> --claim <name>=<value> [--tolerance <p>%] [--json]",
        "  ccjin clean [--older-than <time>] [--json]",
    ];
    for line in usage {
        assert!(has_line(line), "help lacks the usage line: {line}");
    }
    for option in ["--json", "--failed", "--fresh", "--sealed", "--live", "--level <label>", "--log", "-- <command>"] {
        let opens = format!("  {option}  ");
        assert!(help_text().lines().any(|l| l.starts_with(&opens)), "help lacks the option line for {option}");
    }
    let tolerance = help_text().lines().find(|l| l.starts_with("  --tolerance <p>% "));
    assert!(tolerance.is_some_and(|l| l.contains("reproduce:")), "help lacks the option line for --tolerance");
    let at = help_text().lines().find(|l| l.starts_with("  --at <commit> "));
    assert!(at.is_some_and(|l| l.contains("reproduce:")), "help lacks the option line for --at");
    let no_learn = help_text().lines().find(|l| l.starts_with("  --no-learn "));
    assert!(no_learn.is_some_and(|l| l.contains("init:")), "help lacks the option line for --no-learn");
    let options = [
        ("--anywhere", "run, status, show:"),
        ("--flaky-ok", "run, status, proven:"),
        ("--here", "proven:"),
        ("--max-age <time>", "status, proven:"),
        ("--older-than <time>", "clean:"),
    ];
    for (option, verbs) in options {
        let opens = format!("  {option} ");
        let line = help_text().lines().find(|l| l.starts_with(&opens));
        assert!(line.is_some_and(|l| l.contains(verbs)), "help lacks the option line for {option} naming {verbs}");
    }
    assert!(help_text().contains(concat!(
        "  --log            show: print the receipt's whole output, where its log is on this machine\n",
        "  --tests          show: list the receipt's tests, one entry per test the tool reports\n",
    )));
    let verbs = [
        ("status", "each tool its version"),
        ("proven", "--here"),
        ("show", "one receipt"),
        ("init", "validation/jin/"),
        ("learn", "also line"),
        ("install", "~/.local/bin"),
        ("uninstall", "what install placed"),
        ("reproduce", "clean checkout"),
        ("clean", "receipts are kept"),
    ];
    for (verb, token) in verbs {
        let opens = format!("  {verb}  ");
        let line = help_text().lines().find(|l| l.starts_with(&opens));
        assert!(line.is_some_and(|l| l.contains(token)), "help lacks the verbs line for {verb} naming {token}");
    }
}

#[test]
fn lists_every_exit_code() {
    let codes = [
        "exit codes (the first that applies):",
        "  2  usage error, a problem in a check file, no check matches, not a git repository, a commit that does not \
         resolve,",
        "     a check file ccjin init cannot propose (a build file it cannot resolve, or a clash with a check file)",
        "  1  at least one check failed",
        "  5  a run hung or broke, a check is disputed, install could not write, or init could not read or write, or \
         clean could not read the store or remove a file",
        "  3  a check's runner or tool is not available",
        "  4  a check ran no test",
        "  7  a check is flaky, and flaky does not count for it",
        "  6  a check is unproven, or a --failed run passed, which does not prove the check",
        "  0  every selected check is proven, or flaky where flaky counts for it",
    ]
    .join("\n");
    assert!(help_text().contains(&format!("\n{codes}\n")), "help lacks the exit codes, in order:\n{codes}");
}

#[test]
fn has_the_savings_paragraph() {
    let paragraph = help_text().split_once("\ntokens saved:\n").map(|(_, rest)| rest).unwrap_or_default();
    let tokens = [
        "CODETEAM_SESSION",
        ".jin/credits",
        "8 checks",
        "savings_line = true",
        "CCJIN_TOKENS_SAVED=1",
        "CCJIN_TOKENS_SAVED=0",
        "~/.config/ccjin/config.toml",
        "~/.local/state/ccjin/savings.jsonl",
        "[ccjin] tokens saved",
    ];
    for token in tokens {
        assert!(paragraph.contains(token), "the tokens saved paragraph lacks: {token}");
    }
    assert!(!paragraph.contains("tell the user"), "the tokens saved paragraph asks the agent to tell the user");
}

#[test]
fn ends_with_a_next_step() {
    let h = help_text();
    assert!(h.ends_with('\n'));
    assert!(h.lines().last().unwrap().starts_with("next: "));
}

#[test]
fn says_which_verbs_answer_in_this_build() {
    let lines = [
        "  ccjin run answers, for declared checks and for -- <command>.",
        "  ccjin status and ccjin checks answer.",
        "  ccjin init answers.",
        "  ccjin show answers by receipt id or by check.",
        "  ccjin install and ccjin uninstall answer.",
        "  ccjin reproduce answers, for a receipt and for a claim at a commit.",
        "  ccjin proven answers at any commit, read from the commit alone.",
        "  ccjin clean answers.",
    ];
    for line in lines {
        assert!(has_line(line), "help lacks the line: {line}");
    }
    assert!(!help_text().contains("not in this build"), "help says a verb is not in this build");
    assert!(!help_text().contains("--trust"), "help names --trust");
    assert!(!help_text().contains("passes no run output through"), "help says --live passes nothing through");
}

#[test]
fn prints_the_pinned_help_byte_for_byte() {
    assert_eq!(help_text(), include_str!("help_text_expected.txt"));
}
