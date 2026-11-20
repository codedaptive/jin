use crate::missing_tests;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

#[test]
fn names_the_tests_that_ran_before_and_not_now() {
    let before = names(&["a::one", "a::two", "b::three"]);
    let now = names(&["a::one", "b::three"]);
    assert_eq!(missing_tests(&before, &now), names(&["a::two"]));
}

#[test]
fn keeps_the_order_of_the_last_list() {
    let before = names(&["z::last", "a::first", "m::middle", "kept"]);
    let now = names(&["kept"]);
    assert_eq!(missing_tests(&before, &now), names(&["z::last", "a::first", "m::middle"]));
}

#[test]
fn names_each_missing_test_once() {
    let before = names(&["a::dup", "b::kept", "a::dup"]);
    let now = names(&["b::kept"]);
    assert_eq!(missing_tests(&before, &now), names(&["a::dup"]));
}

#[test]
fn new_tests_are_not_missing() {
    let before = names(&["a::one"]);
    let now = names(&["a::one", "a::new"]);
    assert_eq!(missing_tests(&before, &now), Vec::<String>::new());
}

#[test]
fn everything_is_missing_when_nothing_ran_now() {
    let before = names(&["a::one", "a::two"]);
    assert_eq!(missing_tests(&before, &[]), names(&["a::one", "a::two"]));
}

#[test]
fn nothing_is_missing_without_a_last_list() {
    assert_eq!(missing_tests(&[], &names(&["a::one"])), Vec::<String>::new());
}

#[test]
fn names_compare_exactly() {
    let before = names(&["a::One"]);
    let now = names(&["a::one"]);
    assert_eq!(missing_tests(&before, &now), names(&["a::One"]));
}
