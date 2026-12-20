// codechi:test zut
use super::not_known::NotKnown;
use super::not_known_reason::Reason;

#[test]
fn all() {
    let files = vec![
        ("b".into(), "hb".into()),
        ("a".into(), "ha".into()),
        ("b".into(), "different-hash".into()),
        ("c".into(), "hc".into()),
    ];
    assert_eq!(NotKnown::all(&files, Reason::StoreUnusable), vec![
        NotKnown { path: "b".into(), reason: Reason::StoreUnusable },
        NotKnown { path: "a".into(), reason: Reason::StoreUnusable },
        NotKnown { path: "c".into(), reason: Reason::StoreUnusable },
    ]);
}
