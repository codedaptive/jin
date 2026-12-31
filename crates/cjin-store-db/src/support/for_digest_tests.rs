use super::Set;
use crate::support::input_owners::InputOwners;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::TypedValue;

#[test]
fn for_digest_prefers_a_test_only_for_the_matching_digest() {
    let digest = TypedValue::Blob(vec![0xff]);
    let mut group = values(&[("scope", "group"), ("owner", "build:cargo:src"), ("key", "k")], &[]);
    group.insert("digest".into(), digest.clone());
    for (linked, owner, expected) in [
        (digest.clone(), "z", "z"),
        (digest.clone(), "", "the cargo build inputs of src"),
        (TypedValue::Blob(vec![0xfe]), "z", "the cargo build inputs of src"),
    ] {
        let mut test = values(&[("scope", "test"), ("owner", owner), ("key", "k")], &[]);
        test.insert("digest".into(), linked.clone());
        let store = Set { kind: TypedValue::Blob(vec![0xff]), links: vec![group.clone(), test] };
        assert_eq!(InputOwners::for_digest(&store, Some(&digest)).unwrap(), expected, "{linked:?} {owner:?}");
    }
}
