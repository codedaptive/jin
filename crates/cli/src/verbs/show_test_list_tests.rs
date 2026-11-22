use super::show_test_list::show_test_list;
use receipts::FailingTest;

#[test]
fn show_test_list_prints_names_failures_and_note() {
    let rows = [
        (vec![], vec![], "one entry per test the tool reports; a loop inside a test is one entry\n"),
        (vec!["t_alpha", "t_beta"], vec![], "t_alpha\nt_beta\none entry per test the tool reports; a loop inside a test is one entry\n"),
        (vec!["t_alpha", "t_beta"], vec!["t_beta"], "t_alpha\nt_beta  failed\none entry per test the tool reports; a loop inside a test is one entry\n"),
    ];
    for (names, failures, expected) in rows {
        let names: Vec<String> = names.into_iter().map(String::from).collect();
        let failures: Vec<FailingTest> = failures.into_iter().map(|name| FailingTest {
            name: name.into(), place: String::new(), message: String::new(),
        }).collect();
        assert_eq!(show_test_list(&names, &failures), expected, "names: {names:?}");
    }
}
