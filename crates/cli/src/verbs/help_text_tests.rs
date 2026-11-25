use super::help_text;

/// Whether `line` is one whole line of the help.
fn has_line(line: &str) -> bool {
    help_text().lines().any(|l| l == line)
}

/// The help with every run of whitespace made one space, so a sentence the source wraps matches whole.
fn collapsed() -> String {
    help_text().split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn names_each_verb_of_this_build_and_its_options() {
    let usage = [
        "  ccjin run [<check or path>...] [--json] [--failed] [--fresh] [--sealed] [--live] [--level <label>]",
        "  ccjin run [--json] -- <command>...",
        "  ccjin status [<check or path>...] [--json] [--level <label>] [--here] [--max-age <time>]",
        "  ccjin proven <commit> [--json] [--sealed] [--here] [--max-age <time>]",
        "  ccjin show <receipt-id or check> [--json] [--log] [--tests]",
        "  ccjin checks [--json]",
        "  ccjin init [--json]",
        "  ccjin install [--no-place] [--target claude,codex,cursor] [--mode skill] [--location local] [-y] \
         [--json]",
        "  ccjin uninstall [--json]",
        "  ccjin reproduce <receipt> [--at <commit>] [--tolerance <p>%] [--json]",
        "  ccjin reproduce --check <id> --at <commit> --claim <name>=<value> [--tolerance <p>%] [--json]",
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
    for option in ["--here", "--max-age <time>"] {
        let opens = format!("  {option} ");
        let line = help_text().lines().find(|l| l.starts_with(&opens));
        assert!(line.is_some_and(|l| l.contains("status, proven:")), "help lacks the option line for {option}");
    }
    assert!(help_text().contains(concat!(
        "  --log            show: print the receipt's whole output, where its log is on this machine\n",
        "  --tests          show: list the receipt's tests, one entry per test the tool reports\n",
    )));
    let verbs = [
        ("status", "--here"),
        ("proven", "--here"),
        ("show", "one receipt"),
        ("init", "validation/jin/"),
        ("install", "~/.local/bin"),
        ("uninstall", "what install placed"),
        ("reproduce", "clean checkout"),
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
        "  5  a run hung or broke, a check is disputed, install could not write, or init could not read or write",
        "  3  a check's runner or tool is not available",
        "  4  a check ran no test",
        "  6  a check is unproven, or a --failed run passed, which does not prove the check",
        "  0  every selected check is proven",
    ]
    .join("\n");
    assert!(help_text().contains(&format!("\n{codes}\n")), "help lacks the exit codes, in order:\n{codes}");
}

#[test]
fn has_the_savings_paragraph() {
    let sentences = [
        "When at least one run was made or a receipt answered, the text output of ccjin run opens with an estimate of \
         the tokens saved against the raw output of those runs, at characters / 4.",
        "It is an upper bound: the saving against reading that output whole.",
        "savings_line = false in ~/.config/ccjin/config.toml turns the line and its ask off; saved in --json stays.",
    ];
    let h = collapsed();
    for sentence in sentences {
        assert!(h.contains(sentence), "help lacks: {sentence}");
    }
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
    ];
    for line in lines {
        assert!(has_line(line), "help lacks the line: {line}");
    }
    assert!(!help_text().contains("--trust"), "help names --trust");
    assert!(!help_text().contains("passes no run output through"), "help says --live passes nothing through");
}

#[test]
fn states_when_a_savings_line_is_logged() {
    let sentence = "A ccjin run call appends one line to ~/.local/state/ccjin/savings.jsonl when at least one run was \
                    made or a receipt answered, and the exit is not 2.";
    assert!(collapsed().contains(sentence), "help lacks: {sentence}");
    assert!(!help_text().contains("Each such run"));
}

#[test]
fn names_the_verbs_not_in_this_build() {
    for line in ["  clean is not in this build.", "  It answers exit 2, \"ccjin clean is not in this build\"."] {
        assert!(has_line(line), "help lacks the line: {line}");
    }
}
