use super::libtest_words::libtest_words;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn libtest_words_separates_options_with_values_from_name_filters() {
    let rows = [
        ("--skip b_tests:: --test-threads=1 a::", Some(("--skip b_tests:: --test-threads=1", "a::"))),
        ("--nocapture", Some(("--nocapture", ""))),
        ("--exact x", None),
        ("--tests", None),
        ("-p adder", None),
        ("--skip", None),
        ("", Some(("", ""))),
        ("--ignored --skip item18:: swift::", Some(("--ignored --skip item18::", "swift::"))),
        ("x -Z unstable-options y --format=json", Some(("-Z unstable-options --format=json", "x y"))),
        ("-Zunstable-options x", Some(("-Zunstable-options", "x"))),
    ];
    let wrong: Vec<_> = rows
        .into_iter()
        .filter_map(|(input, expected)| {
            let got = libtest_words(&words(input));
            (got != expected.map(|(options, names)| (words(options), words(names))))
                .then(|| format!("{input} gave {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
