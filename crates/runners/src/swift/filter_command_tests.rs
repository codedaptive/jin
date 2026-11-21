use super::filter_command;

/// A case: its label, the names, and the words expected.
type Row<'a> = (&'a str, &'a [&'a str], Option<&'a [&'a str]>);

fn words(text: &[&str]) -> Vec<String> {
    text.iter().map(|word| word.to_string()).collect()
}

#[test]
fn narrows_the_run_to_the_named_tests() {
    let run = words(&["swift", "test", "--parallel"]);
    let rows: &[Row] = &[
        ("no names", &[], None),
        ("a display name cannot be filtered", &["addPasses()", "\"Adds wrongly\""], None),
        (
            "xctest, rows by their function once, swift testing",
            &["ArithTests.XCArithTests/testAddFails", "even(n:) [n → 3]", "even(n:) [n → 4]", "addFails()"],
            Some(&[
                "swift", "test", "--parallel",
                "--filter", "ArithTests\\.XCArithTests/testAddFails",
                "--filter", "even\\(n:\\)",
                "--filter", "addFails\\(\\)",
            ]),
        ),
        (
            "every special character escaped",
            &["a.b+c*d?e(f)g[h]i{j}k|l^m$n\\o"],
            Some(&["swift", "test", "--parallel", "--filter", "a\\.b\\+c\\*d\\?e\\(f\\)g\\[h\\]i\\{j\\}k\\|l\\^m\\$n\\\\o"]),
        ),
    ];
    for (label, names, expected) in rows {
        assert_eq!(filter_command(&run, &words(names)), expected.map(words), "{label}");
    }
}
