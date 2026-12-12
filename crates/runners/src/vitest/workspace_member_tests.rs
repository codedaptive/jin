use super::workspace_member::workspace_member;

#[test]
fn matches_a_folder_against_the_roots_patterns_as_yarn_1_does() {
    let rows: [(&[&str], &str, bool); 16] = [
        (&["packages/*"], "packages/app", true),
        (&["packages/*"], "packages/app/x", false),
        (&["packages/*"], "other/app", false),
        (&["packages/**"], "packages/a/b", true),
        (&["packages/**"], "packages/.cache/b", false),
        (&["**"], "a", true),
        (&["app"], "app", true),
        (&["app"], "apps", false),
        (&["./packages/*/"], "packages/app", false),
        (&["./app"], "app", false),
        (&["app/"], "app", false),
        (&["*"], ".hidden", false),
        (&["packages/*", "!packages/skip"], "packages/skip", false),
        (&["packages/*", "!packages/skip"], "packages/keep", true),
        (&["p?ckages/*"], "packages/app", true),
        (&["p?ckages/*"], "pckages/app", false),
    ];
    let mut failures = Vec::new();
    for (patterns, relative, expected) in rows {
        let owned: Vec<String> = patterns.iter().map(|p| p.to_string()).collect();
        let found = workspace_member(&owned, relative);
        if found != expected {
            failures.push(format!("{patterns:?} vs {relative}: {found}, expected {expected}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn brace_patterns_are_not_read() {
    assert!(!workspace_member(&["{a,b}".to_string()], "a"));
}
