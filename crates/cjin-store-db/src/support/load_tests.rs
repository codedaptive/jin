use crate::support::input_owners::tests::Set;
use crate::support::predicates::values;
use crate::support::set_cache::SetCache;
use ccsrv_db::persistence_kit::TypedValue;
use cjin_rows::{program_hash, Row};

#[test]
fn rows_require_readable_input_rows() {
    use TypedValue::{Blob, Int, Text};
    let digest = program_hash(b"[3]");
    let link = |owner: &str, hash: &str| values(&[("scope", "test"), ("owner", owner), ("key", "k"), ("digest", hash)], &[]);
    let shared = vec![link("z", &digest), link("a", &digest), link("0", &program_hash(b"[4]"))];
    let group = values(&[("scope", "group"), ("owner", "build:cargo:src"), ("key", "k"), ("digest", &digest)], &[]);
    let damaged = Blob(vec![0xff]);
    for (case, kind, links, swept, expected, owner) in [
        ("readable", Text("wt".into()), vec![], None, Some(vec![Row::new("wt", "file", "hash")]), None),
        ("blob kind", damaged.clone(), vec![], None, None, Some("the store's input sets")),
        ("first verified test", damaged.clone(), shared, None, None, Some("a")),
        ("swept test", damaged.clone(), vec![], Some("b"), None, Some("b")),
        ("unlinked set", damaged.clone(), vec![], Some("?"), None, Some("the store's input sets")),
        ("group only", damaged, vec![group], None, None, Some("the cargo build inputs of src")),
    ] {
        let mut unread = Vec::new();
        let actual = SetCache::default().load(&Set { kind, links }, &digest, swept, &mut unread).unwrap();
        assert_eq!(actual.map(|rows| rows.to_vec()), expected, "{case}");
        let Some(owner) = owner else {
            assert!(unread.is_empty(), "{case}");
            continue;
        };
        assert_eq!(unread.len(), 1, "{case}");
        assert_eq!(unread[0].key, vec![
            Some(Text("inputs".into())), Some(Text("input_rows".into())), Some(Int(3)),
            Some(Blob(vec![0xff])), Some(Text("file".into())), Some(Text("hash".into())),
        ], "{case}");
        assert_eq!(unread[0].unread.name, owner, "{case}");
        assert_eq!(unread[0].unread.reason, "its kind cannot be read", "{case}");
    }
}
