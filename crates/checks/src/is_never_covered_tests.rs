use crate::is_never_covered;

#[test]
fn the_two_receipt_folders_are_never_covered() {
    assert!(is_never_covered("validation/jin"));
    assert!(is_never_covered(".jin"));
}

#[test]
fn anything_under_them_is_never_covered() {
    assert!(is_never_covered("validation/jin/store-unit/r1.json"));
    assert!(is_never_covered("validation/jin/"));
    assert!(is_never_covered(".jin/cache"));
}

#[test]
fn names_that_only_start_the_same_are_covered() {
    assert!(!is_never_covered("validation/jins"));
    assert!(!is_never_covered("validation/jin.toml"));
    assert!(!is_never_covered(".jinrc"));
    assert!(!is_never_covered("validation"));
}

#[test]
fn the_same_names_deeper_in_the_tree_are_covered() {
    assert!(!is_never_covered("crates/x/.jin"));
    assert!(!is_never_covered("crates/x/validation/jin"));
}

#[test]
fn ordinary_paths_and_the_root_are_covered() {
    assert!(!is_never_covered("src/lib.rs"));
    assert!(!is_never_covered("."));
}
