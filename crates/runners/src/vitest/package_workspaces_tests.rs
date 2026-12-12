use super::package_workspaces::package_workspaces;

#[test]
fn reads_the_workspace_patterns_as_yarn_1_does() {
    let rows: [(&str, &str, Option<&[&str]>); 27] = [
        ("lone surrogate", r#"{"workspaces":["a\ud83d"]}"#, Some(&["a\u{FFFD}"])),
        ("plain array", r#"{"name":"r","workspaces":["packages/*","tools/cli"]}"#, Some(&["packages/*", "tools/cli"])),
        ("byte order mark", "\u{feff}{\"workspaces\":[\"a\"]}", Some(&["a"])),
        ("empty array", r#"{ "workspaces" : [ ] }"#, Some(&[])),
        ("object with packages", r#"{"workspaces":{"packages":["apps/*"],"nohoist":["**/x"]}}"#, Some(&["apps/*"])),
        ("object without packages", r#"{"workspaces":{"nohoist":["**/x"]}}"#, None),
        ("nested keys before and after",
            "{\"scripts\":{\"test\":\"vitest run\",\"deep\":{\"a\":[1,-2.5e3,true]}},\n\
             \"workspaces\":[\"packages/*\"],\n\
             \"dependencies\":{\"vitest\":\"^4.1.12\"},\"list\":[{\"a\":null},{\"b\":false},[]]}",
            Some(&["packages/*"])),
        ("escaped strings", r#"{"note":"a \"q\" \\ é 😀","workspaces":["p\/a*"]}"#,
            Some(&["p/a*"])),
        ("repeated key, last wins", r#"{"workspaces":["a"],"workspaces":["b"]}"#, Some(&["b"])),
        ("no workspaces", r#"{"name":"app","version":"1.0.0"}"#, None),
        ("malformed", r#"{"workspaces":["packages/*"]"#, None),
        ("trailing text", r#"{"workspaces":["packages/*"]} x"#, None),
        ("workspaces a string", r#"{"workspaces":"packages/*"}"#, None),
        ("non-string entry", r#"{"workspaces":["packages/*",3]}"#, None),
        ("number 1-2", r#"{"n":1-2,"workspaces":["a"]}"#, None),
        ("number 01", r#"{"n":01,"workspaces":["a"]}"#, None),
        ("number 1.", r#"{"n":1.,"workspaces":["a"]}"#, None),
        ("number .5", r#"{"n":.5,"workspaces":["a"]}"#, None),
        ("number 1e", r#"{"n":1e,"workspaces":["a"]}"#, None),
        ("number -", r#"{"n":-,"workspaces":["a"]}"#, None),
        ("number +1", r#"{"n":+1,"workspaces":["a"]}"#, None),
        ("number 1.2.3", r#"{"n":1.2.3,"workspaces":["a"]}"#, None),
        ("number 0", r#"{"n":0,"workspaces":["a"]}"#, Some(&["a"])),
        ("number -0.5", r#"{"n":-0.5,"workspaces":["a"]}"#, Some(&["a"])),
        ("number 1e10", r#"{"n":1e10,"workspaces":["a"]}"#, Some(&["a"])),
        ("number 2E-3", r#"{"n":2E-3,"workspaces":["a"]}"#, Some(&["a"])),
        ("number 10", r#"{"n":10,"workspaces":["a"]}"#, Some(&["a"])),
    ];
    let mut failures = Vec::new();
    for (label, text, expected) in rows {
        let expected: Option<Vec<String>> = expected.map(|list| list.iter().map(|s| s.to_string()).collect());
        let found = package_workspaces(text);
        if found != expected {
            failures.push(format!("{label}: {found:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
