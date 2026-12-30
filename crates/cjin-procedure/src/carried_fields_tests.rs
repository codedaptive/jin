// codechi:test zut
use crate::carried_fields::carried_fields;
use cjin_store::{History, LISTING_NOTE_KIND};
use store_memory::Memory;

#[test]
fn never_carries_past_a_newer_failure() {
    let roles = r#"{"a/test.py":"TestFile"}"#;
    for (newest, readable, expected) in [
        (None, true, Some("free")),
        (None, false, Some(cjin_rows::NO_READS)),
        (Some("code\tcollection failed"), true, None),
        (Some("unreadable:none\tcollection failed"), false, None),
        (Some("code\t\t{}\tunreadable:1"), true, None),
        (Some("code\t"), true, None),
    ] {
        let store = Memory::default();
        store.save_feedback(LISTING_NOTE_KIND, &["old".into()], &format!("py:a\tcode\t\t{roles}\tfree")).unwrap();
        if let Some(fields) = newest {
            store.save_feedback(LISTING_NOTE_KIND, &["new".into()], &format!("py:a\t{fields}")).unwrap();
        }
        let actual = carried_fields(&store, "py:a", readable).unwrap();
        assert_eq!(actual, expected.map(|free| (roles.to_owned(), free.to_owned())), "{newest:?}, {readable}");
    }
}
