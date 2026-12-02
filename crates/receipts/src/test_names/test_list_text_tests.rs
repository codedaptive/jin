use super::test_list_text;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn names_are_sorted_deduplicated_and_each_ends_a_line() {
    assert_eq!(test_list_text(&names(&["b::two", "a::one", "b::two", "a::b"])), "a::b\na::one\nb::two\n");
}

#[test]
fn no_names_give_empty_text() {
    assert_eq!(test_list_text(&[]), "");
}
