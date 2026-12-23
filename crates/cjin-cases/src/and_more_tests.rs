// codechi:test zut
use crate::and_more;

#[test]
fn and_more_counts_items_not_shown() {
    let mut failures = Vec::new();
    for (items, shown, expected) in [
        (vec![0, 1], 3, None),
        (vec![0, 1, 2], 3, None),
        (vec![0, 1, 2, 3, 4], 3, Some("and 2 more")),
        (vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], 10, Some("and 2 more")),
        (vec![0, 1], 1, Some("and 1 more")),
        (vec![], 0, None),
    ] {
        let actual = and_more(&items, shown);
        if actual.as_deref() != expected {
            failures.push(format!("{} items, {shown} shown: got {actual:?}, expected {expected:?}", items.len()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
