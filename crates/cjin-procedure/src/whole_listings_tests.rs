// codechi:test zut
use crate::whole_listings::whole_listings;
use cjin_discovery::Refused;

#[test]
fn whole_listings_are_the_visited_sources_neither_failed_nor_untraced() {
    let names = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    for (label, visited, failed, tracer_faulted, unkept, expected) in [
        ("a listing saved before a stop is whole, the stopped one is not", &["py:a", "py:b"][..], &["py:b"][..], &[][..], &[][..], vec!["py:a"]),
        ("the listings either side of a fatal one are whole", &["py:a", "py:b", "py:c"][..], &["py:b"][..], &[][..], &[][..], vec!["py:a", "py:c"]),
        ("an untraced listing is not whole", &["py:a", "py:b"][..], &[][..], &["py:a"][..], &[][..], vec!["py:b"]),
        ("a listing not kept is not whole", &["py:a", "py:b"][..], &[][..], &[][..], &["py:a"][..], vec!["py:b"]),
        ("nothing visited lists nothing", &[][..], &[][..], &[][..], &[][..], vec![]),
        ("every visited source whole keeps walk order", &["rs:b", "py:a"][..], &[][..], &[][..], &[][..], vec!["rs:b", "py:a"]),
    ] {
        let refused = Refused { visited: names(visited), failed: names(failed), tracer_faulted: names(tracer_faulted),
            unkept: unkept.iter().map(|source| ((*source).into(), "line".into(), vec![])).collect(), ..Refused::default() };
        assert_eq!(whole_listings(&refused), expected, "{label}");
    }
}
