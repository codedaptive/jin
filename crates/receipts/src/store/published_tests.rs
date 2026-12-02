use super::Published;

#[test]
fn published_holds_whether_it_shared_and_what_it_removed() {
    let published = Published { shared: true, removed: vec!["0123456789abcdef".into(), "fedcba9876543210".into()] };
    assert!(published.shared);
    assert_eq!(published.removed, vec!["0123456789abcdef".to_owned(), "fedcba9876543210".to_owned()]);
}

#[test]
fn a_different_shared_flag_or_removed_list_differs() {
    let base = Published { shared: true, removed: vec!["0123456789abcdef".into()] };
    assert_ne!(base, Published { shared: false, removed: vec!["0123456789abcdef".into()] });
    assert_ne!(base, Published { shared: true, removed: Vec::new() });
    assert_eq!(base, Published { shared: true, removed: vec!["0123456789abcdef".into()] });
}

#[test]
fn a_cloned_published_equals_the_original() {
    let published = Published { shared: false, removed: vec!["0123456789abcdef".into()] };
    let copy = published.clone();
    assert_eq!(copy, published);
    assert!(!copy.shared);
}
