use super::missing_tests;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn names_that_ran_before_and_not_now_are_missing_sorted() {
    let earlier = names(&["z::gone", "a::kept", "m::gone", "z::gone"]);
    let now = names(&["a::kept", "n::new"]);
    assert_eq!(missing_tests(&earlier, &now), names(&["m::gone", "z::gone"]));
}

#[test]
fn new_names_are_not_missing() {
    assert!(missing_tests(&names(&["a"]), &names(&["a", "b"])).is_empty());
}

#[test]
fn with_no_earlier_list_nothing_is_missing() {
    assert!(missing_tests(&[], &names(&["a"])).is_empty());
}

#[test]
fn when_nothing_runs_every_earlier_name_is_missing() {
    assert_eq!(missing_tests(&names(&["b", "a"]), &[]), names(&["a", "b"]));
}

/// A case: its label, the earlier list, the list now and the names expected gone.
type Row = (&'static str, &'static [&'static str], &'static [&'static str], &'static [&'static str]);

#[test]
fn missing_tests_compare_names_in_stored_form() {
    let cases: &[Row] = &[
        (
            "secret present in both runs",
            &["secret-42c842031e73fa74", "a::plain"],
            &["password=hunter2", "a::plain"],
            &[],
        ),
        (
            "gone raw secret is returned in stored form",
            &["password=hunter2"],
            &[],
            &["secret-42c842031e73fa74"],
        ),
        (
            "stored secret on both sides",
            &["secret-42c842031e73fa74"],
            &["secret-42c842031e73fa74"],
            &[],
        ),
    ];

    let wrong: Vec<(&str, Vec<String>)> = cases
        .iter()
        .map(|&(label, earlier, now, expected)| (label, missing_tests(&names(earlier), &names(now)), names(expected)))
        .filter(|(_, got, expected)| got != expected)
        .map(|(label, got, _)| (label, got))
        .collect();
    assert!(wrong.is_empty(), "rows with the wrong names gone: {wrong:?}");
}
