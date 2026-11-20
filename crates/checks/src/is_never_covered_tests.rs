use crate::is_never_covered;

#[test]
fn the_two_receipt_folders_are_never_covered() {
    assert!(is_never_covered("validation/tensile"));
    assert!(is_never_covered(".tensile"));
}

#[test]
fn anything_under_them_is_never_covered() {
    assert!(is_never_covered("validation/tensile/store-unit/r1.json"));
    assert!(is_never_covered("validation/tensile/"));
    assert!(is_never_covered(".tensile/cache"));
}

#[test]
fn names_that_only_start_the_same_are_covered() {
    assert!(!is_never_covered("validation/tensiles"));
    assert!(!is_never_covered("validation/tensile.toml"));
    assert!(!is_never_covered(".tensilerc"));
    assert!(!is_never_covered("validation"));
}

#[test]
fn the_same_names_deeper_in_the_tree_are_covered() {
    assert!(!is_never_covered("crates/x/.tensile"));
    assert!(!is_never_covered("crates/x/validation/tensile"));
}

#[test]
fn ordinary_paths_and_the_root_are_covered() {
    assert!(!is_never_covered("src/lib.rs"));
    assert!(!is_never_covered("."));
}
