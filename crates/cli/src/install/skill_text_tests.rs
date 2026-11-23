use super::SKILL_TEXT;

#[test]
fn front_matter_names_the_skill() {
    let mut lines = SKILL_TEXT.lines();
    assert_eq!(lines.next(), Some("---"));
    assert_eq!(lines.next(), Some("name: tensile"));
    assert!(lines.next().is_some_and(|line| line.starts_with("description: ") && line.len() > 13));
    assert_eq!(lines.next(), Some("---"));
}

#[test]
fn carries_each_command_exit_code_and_the_savings_switch() {
    for verb in ["run", "status", "proven", "show", "checks", "init"] {
        assert!(SKILL_TEXT.contains(&format!("`tensile {verb} ")), "{verb}");
    }
    for code in 0..=6 {
        assert!(SKILL_TEXT.contains(&format!("- {code}: ")), "{code}");
    }
    let tokens = [
        "`tn`",
        "--json",
        "--here",
        "--max-age <time>",
        "--trust <ref>",
        "validation/tensile.pub",
        "`saved`",
        "savings_line = false",
        "~/.config/tensile/config.toml",
    ];
    for token in tokens {
        assert!(SKILL_TEXT.contains(token), "{token}");
    }
}
