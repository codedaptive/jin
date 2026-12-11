use super::SKILL_TEXT;

#[test]
fn front_matter_names_the_skill() {
    let mut lines = SKILL_TEXT.lines();
    assert_eq!(lines.next(), Some("---"));
    assert_eq!(lines.next(), Some("name: ccjin"));
    assert!(lines.next().is_some_and(|line| line.starts_with("description: ") && line.len() > 13));
    assert_eq!(lines.next(), Some("---"));
}

#[test]
fn carries_each_command_exit_code_and_the_savings_switch() {
    let usages = [
        (
            "run",
            "`ccjin run [<check or path>...] [--json] [--failed] [--fresh] [--sealed] [--live] [--level <label>]\n  \
             [--anywhere] [--flaky-ok]`",
        ),
        ("run --", "`ccjin run [--json] -- <command>...`"),
        (
            "status",
            "`ccjin status [<check or path>...] [--json] [--level <label>] [--anywhere] [--flaky-ok] [--max-age <time>]`",
        ),
        ("proven", "`ccjin proven <commit> [--json] [--sealed] [--here] [--flaky-ok] [--max-age <time>]`"),
        ("show", "`ccjin show <receipt-id or check> [--json] [--log] [--tests] [--anywhere]`"),
        ("checks", "`ccjin checks [--json]`"),
        ("init", "`ccjin init [--json] [--no-learn]`"),
        ("learn", "`ccjin learn [<check or path>...] [--json]`"),
        ("reproduce", "`ccjin reproduce <receipt> [--at <commit>] [--tolerance <p>%] [--json]`"),
        (
            "reproduce --check",
            "`ccjin reproduce --check <id> --at <commit> --claim <name>=<value> [--tolerance <p>%] [--json]`",
        ),
        ("stats", "`ccjin stats [--since <time>] [--json]`"),
        ("clean", "`ccjin clean [--older-than <time>] [--json]`"),
        (
            "install",
            "`ccjin install [--no-place] [--target claude,codex,cursor] [--mode skill] [--location local] [-y] [--json]`",
        ),
        ("uninstall", "`ccjin uninstall [--json]`"),
        ("help", "`ccjin help`"),
    ];
    let mut failures = Vec::new();
    for (name, usage) in usages {
        if !SKILL_TEXT.contains(usage) {
            failures.push(format!("{name}: no {usage:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    for code in 0..=7 {
        assert!(SKILL_TEXT.contains(&format!("- {code}: ")), "{code}");
    }
    let tokens = [
        "`saved`",
        "savings_line = true",
        "CCJIN_TOKENS_SAVED=1",
        "CCJIN_TOKENS_SAVED=0",
        "moot = true",
        "CCJIN_MOOT",
        "mootx01",
        "~/.config/ccjin/config.toml",
        "[ccjin] tokens saved",
        "CODETEAM_SESSION",
        "`validation/jin/** -diff merge=binary`",
    ];
    for token in tokens {
        assert!(SKILL_TEXT.contains(token), "{token}");
    }
    assert!(!SKILL_TEXT.contains("tell the user"), "the skill asks the agent to tell the user");
}
