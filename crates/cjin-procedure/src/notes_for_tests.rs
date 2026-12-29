// codechi:test zut
use crate::kept_listings::KeptListing;
use crate::notes_for::notes_for;

#[test]
fn notes_for_returns_only_the_source_newest_first() {
    let notes = [("py:a", "first", ""), ("py:b", "other", ""), ("py:a", "second", "failed"), ("py:a", "third", "")]
        .map(|(source, code, why)| KeptListing {
            source: source.into(), code: code.into(), why: why.into(), roles: None, free: None, key: None,
        });
    for (source, expected) in [("py:a", vec!["third", "second", "first"]), ("py:b", vec!["other"]), ("py:c", vec![])] {
        let codes: Vec<_> = notes_for(&notes, source).map(|note| note.code.as_str()).collect();
        assert_eq!(codes, expected, "{source}");
    }
}
