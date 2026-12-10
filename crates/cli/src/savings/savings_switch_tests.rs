use super::savings_switch;

fn switch_of(config: &str) -> (bool, Option<String>) {
    savings_switch(Some(config), "savings_line")
}

#[test]
fn wo_cli_67_savings_switch() {
    let warning = Some("ccjin: ignoring ~/.config/ccjin/config.toml: unknown key colour".to_owned());
    let rows = [
        ("stats = false", "stats", (false, None)),
        ("stats = false", "savings_line", (true, None)),
        ("stats = false\nsavings_line = true", "stats", (false, None)),
        ("stats = false\nsavings_line = true", "savings_line", (true, None)),
        ("stats = false\nsavings_line = false\ncolour = true", "stats", (true, warning.clone())),
        ("stats = false\nsavings_line = false\ncolour = true", "savings_line", (true, warning)),
        ("moot = true\nstats = false", "stats", (false, None)),
    ];
    for (config, key, expected) in rows {
        assert_eq!(savings_switch(Some(config), key), expected, "{config} {key}");
    }
}

#[test]
fn no_file_is_on_without_warning() {
    assert_eq!(savings_switch(None, "savings_line"), (true, None));
}

#[test]
fn true_is_on() {
    assert_eq!(switch_of("savings_line = true\n"), (true, None));
}

#[test]
fn false_is_off() {
    assert_eq!(switch_of("savings_line = false\n"), (false, None));
}

#[test]
fn spaces_around_equals_are_optional() {
    assert_eq!(switch_of("savings_line=false"), (false, None));
}

#[test]
fn blank_and_comment_lines_are_accepted() {
    assert_eq!(switch_of("# my ccjin settings\n\n   \n  # indented comment\nsavings_line = false\n"), (false, None));
}

#[test]
fn a_trailing_comment_is_accepted() {
    assert_eq!(switch_of("savings_line = false # quiet, please\n"), (false, None));
}

#[test]
fn an_empty_file_is_on() {
    assert_eq!(switch_of(""), (true, None));
}

#[test]
fn an_unknown_key_is_ignored_with_its_name() {
    assert_eq!(
        switch_of("savings_line = false\ncolour = true\n"),
        (true, Some("ccjin: ignoring ~/.config/ccjin/config.toml: unknown key colour".to_owned()))
    );
}

#[test]
fn a_line_without_equals_does_not_parse() {
    assert_eq!(
        switch_of("# settings\nsavings_line false\n"),
        (true, Some("ccjin: ignoring ~/.config/ccjin/config.toml: line 2 does not parse".to_owned()))
    );
}

#[test]
fn a_value_other_than_true_or_false_does_not_parse() {
    assert_eq!(
        switch_of("savings_line = \"false\"\n"),
        (true, Some("ccjin: ignoring ~/.config/ccjin/config.toml: line 1 does not parse".to_owned()))
    );
}

#[test]
fn a_table_header_does_not_parse() {
    assert_eq!(
        switch_of("\n\n[savings]\n"),
        (true, Some("ccjin: ignoring ~/.config/ccjin/config.toml: line 3 does not parse".to_owned()))
    );
}
