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
