use super::test_list_hash;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_hash_is_the_first_16_hex_of_the_list_text() {
    // printf 'a\nb\n' | shasum -a 256
    assert_eq!(test_list_hash(&names(&["a", "b"])), "911169ddaaf146af");
}

#[test]
fn order_and_repeats_do_not_change_it() {
    assert_eq!(test_list_hash(&names(&["b", "a", "b"])), "911169ddaaf146af");
}

#[test]
fn no_names_hash_the_empty_text() {
    assert_eq!(test_list_hash(&[]), "e3b0c44298fc1c14");
}
