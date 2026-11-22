use super::report_command::report_command;

fn words(text: &[&str]) -> Vec<String> {
    text.iter().map(|word| word.to_string()).collect()
}

#[test]
fn report_command_adds_v_after_go_test_unless_per_test_lines_are_asked_for() {
    let rows: [(&[&str], &[&str]); 14] = [
        (&["make", "test"], &["make", "test"]),
        (&["make", "test", "./..."], &["make", "test", "./..."]),
        (&["/usr/local/go/bin/go", "test", "./..."], &["/usr/local/go/bin/go", "test", "-v", "./..."]),
        (&["go", "test", "./..."], &["go", "test", "-v", "./..."]),
        (&["go", "test", "-race", "./pkg"], &["go", "test", "-v", "-race", "./pkg"]),
        (&["go", "test", "-v", "./..."], &["go", "test", "-v", "./..."]),
        (&["go", "test", "-v=true", "./..."], &["go", "test", "-v=true", "./..."]),
        (&["go", "test", "-json", "./..."], &["go", "test", "-json", "./..."]),
        (&["go", "test", "--json", "./..."], &["go", "test", "--json", "./..."]),
        (&["go", "test", "-test.v", "./..."], &["go", "test", "-test.v", "./..."]),
        (&["go", "test", "./...", "-args", "-v"], &["go", "test", "-v", "./...", "-args", "-v"]),
        (&["go", "vet", "./..."], &["go", "vet", "./..."]),
        (
            &["env", "CGO_ENABLED=0", "go", "test", "./..."],
            &["env", "CGO_ENABLED=0", "go", "test", "-v", "./..."],
        ),
        (&["env", "make", "go", "test", "./..."], &["env", "make", "go", "test", "./..."]),
    ];
    for (run, expected) in rows {
        assert_eq!(report_command(&words(run)), words(expected), "{run:?}");
    }
}
