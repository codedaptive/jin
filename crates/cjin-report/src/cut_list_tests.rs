// codechi:test zut
use crate::cut_list;

#[test]
fn cut_list_counts_only_omitted_items() {
    for (items, expected, suffix) in [
        (vec!["a", "b"], vec!["a", "b"], None),
        (vec!["a", "b", "c"], vec!["a", "b", "c"], None),
        (vec!["a", "b", "c", "d", "e"], vec!["a", "b", "c"], Some("and 2 more")),
    ] {
        let (shown, more) = cut_list(&items, 3);
        assert_eq!((shown, more.as_deref()), (expected, suffix), "{items:?}");
    }
}
