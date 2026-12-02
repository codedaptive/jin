use super::disputed_tests_text;

#[test]
fn disputed_tests_text_names_each_test_or_says_none_is_named() {
    let rows: [(&[&str], &str); 3] = [
        (&[], "no test both passed and failed"),
        (&["t_alpha"], "t_alpha passed and failed on this code"),
        (&["t_alpha", "t_beta"], "t_alpha, t_beta passed and failed on this code"),
    ];
    for (tests, expected) in rows {
        let tests: Vec<String> = tests.iter().map(|t| t.to_string()).collect();
        assert_eq!(disputed_tests_text(&tests), expected, "{tests:?}");
    }
}
