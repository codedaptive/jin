use crate::merge_versions::merge_versions;

#[test]
fn merge_versions_keeps_only_agreement() {
    for (prior, pair, expected) in [
        (None, ("3.13", "8.3"), Some(("3.13", "8.3"))),
        (Some(Some(("3.13", "8.3"))), ("3.13", "8.3"), Some(("3.13", "8.3"))),
        (Some(Some(("3.13", "8.3"))), ("3.12", "8.3"), None),
        (Some(Some(("3.13", "8.3"))), ("3.13", "8.4"), None),
        (Some(None), ("3.13", "8.3"), None),
    ] {
        assert_eq!(merge_versions(prior.as_ref(), pair), expected, "{prior:?} + {pair:?}");
    }
}
