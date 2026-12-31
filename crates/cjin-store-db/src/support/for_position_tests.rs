use super::Set;
use crate::support::input_owners::InputOwners;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::TypedValue;
use cjin_rows::program_hash;

#[test]
fn for_position_prefers_a_readable_test_sharing_the_position() {
    let digest = program_hash(b"[3]");
    let listing = values(&[("scope", "inventory"), ("owner", "py:src"), ("key", "k"), ("digest", &digest)], &[]);
    for (test, expected) in [
        (TypedValue::Text("z".into()), "z"),
        (TypedValue::Text(String::new()), "the py listing of src"),
        (TypedValue::Blob(vec![0xff]), "the py listing of src"),
    ] {
        let mut link = values(&[("scope", "test"), ("key", "k"), ("digest", &digest)], &[]);
        link.insert("owner".into(), test.clone());
        let store = Set { kind: TypedValue::Blob(vec![0xff]), links: vec![listing.clone(), link] };
        let mut owners = InputOwners::default();
        assert_eq!(owners.for_position(&store, 3, None).unwrap(), expected, "{test:?}");
        assert_eq!(owners.for_position(&store, 4, None).unwrap(), "the store's input sets", "{test:?}");
    }
}
