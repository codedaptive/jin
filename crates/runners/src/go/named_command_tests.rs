use super::named_command::named_command;

fn words(text: &[&str]) -> Vec<String> {
    text.iter().map(|word| word.to_string()).collect()
}

/// (run words, names, run words expected).
type Row<'a> = (&'a [&'a str], &'a [&'a str], Option<&'a [&'a str]>);

#[test]
fn named_command_puts_the_named_sets_run_pattern_after_test() {
    let ab: &[&str] = &["TestA", "TestB"];
    let run_ab = "-run=^(TestA|TestB)$";
    let pass: &[&str] = &["TestPass"];
    let rows: [Row<'_>; 11] = [
        (&["go", "test", "./..."], ab, Some(&["go", "test", run_ab, "./..."])),
        (&["go", "test", "-json", "./...", "-run", "^TestOld$"], ab, Some(&["go", "test", run_ab, "-json", "./..."])),
        (&["go", "test", "-run=X", "./..."], ab, Some(&["go", "test", run_ab, "./..."])),
        (&["go", "test", "-test.run", "X", "--run=Y", "./..."], ab, Some(&["go", "test", run_ab, "./..."])),
        (
            &["go", "test", "./...", "-args", "-run", "foo"],
            ab,
            Some(&["go", "test", run_ab, "./...", "-args", "-run", "foo"]),
        ),
        (&["sh", "-c", "go test ./..."], ab, None),
        (&["go", "test", "./..."], &["TestA", "TestT/a"], None),
        (&["make", "test"], pass, None),
        (&["just", "test"], pass, None),
        (
            &["env", "CGO_ENABLED=0", "go", "test", "./..."],
            pass,
            Some(&["env", "CGO_ENABLED=0", "go", "test", "-run=^(TestPass)$", "./..."]),
        ),
        (&["env", "make", "go", "test"], pass, None),
    ];
    for (run, names, expected) in rows {
        assert_eq!(named_command(&words(run), &words(names)), expected.map(words), "{run:?} {names:?}");
    }
}
