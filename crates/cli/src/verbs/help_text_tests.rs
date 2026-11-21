use super::help_text;

#[test]
fn names_the_four_verbs_and_their_options() {
    let h = help_text();
    let words = ["tn run", "tn status", "tn proven <commit>", "tn checks"];
    let options = ["--json", "--failed", "--fresh", "--sealed", "--live", "--level"];
    for word in words.into_iter().chain(options) {
        assert!(h.contains(word), "help lacks {word}");
    }
}

#[test]
fn lists_every_exit_code() {
    let h = help_text();
    for code in 0..=6 {
        assert!(h.lines().any(|l| l.starts_with(&format!("  {code}  "))), "help lacks exit code {code}");
    }
}

#[test]
fn has_the_savings_paragraph() {
    let h = help_text();
    let parts = [
        "characters / 4",
        "upper bound",
        "savings_line = false",
        "~/.config/tensile/config.toml",
        "~/.local/state/tensile/savings.jsonl",
    ];
    for part in parts {
        assert!(h.contains(part), "help lacks {part}");
    }
}

#[test]
fn ends_with_a_next_step() {
    let h = help_text();
    assert!(h.ends_with('\n'));
    assert!(h.lines().last().unwrap().starts_with("next: "));
}

const ANSWERS: &str = "tn checks and tn status answer; tn proven answers for a commit that is HEAD in a clean folder.";
const NOT_BUILT: &str = "tn run, and tn proven at any other commit, answer exit 3 \"not built\" and name the API they \
                         wait on: runners has no run of a check yet, and receipts no read of a commit's tree.";

#[test]
fn says_which_verbs_answer_and_which_are_not_built_in_this_build() {
    // The source wraps the second sentence across lines; collapsing whitespace lets each match whole, so every verb
    // is checked against its own exit code and condition rather than against a token found elsewhere in the section.
    let h = help_text().split_whitespace().collect::<Vec<_>>().join(" ");
    for sentence in [ANSWERS, NOT_BUILT] {
        assert!(h.contains(sentence), "help lacks: {sentence}");
    }
}

#[test]
fn states_when_a_savings_line_is_logged() {
    let h = help_text();
    assert!(h.contains("A tn run call appends one line to ~/.local/state/tensile/savings.jsonl"));
    assert!(h.contains("least one run was made or a receipt answered, and the exit is not 2."));
    assert!(!h.contains("Each such run"));
}

#[test]
fn names_the_verbs_not_in_this_build() {
    let h = help_text();
    assert!(h.contains("show, reproduce, init, clean, install and uninstall are not in"));
    assert!(h.contains("\"tn <verb> is not in this build\""));
}
