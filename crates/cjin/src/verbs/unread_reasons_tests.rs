// codechi:test zut
use super::unread_reasons::unread_reasons;
use cjin_store::{RecordTime::*, StoredObservation, StoredOutcome, Unusable};
use std::cell::RefCell;

#[test]
fn each_record_is_named_once_under_its_first_key_with_every_reason_newest_first() {
    let unusable = Unusable::new("late").to_string();
    for (case, keys, expected, expected_lookups) in [
        ("newest first, an unreadable time newest, each once",
            vec![(vec![("a", "first"), ("b", "second"), ("c", "first"), ("d", "missing")], Some((None, "extra")))],
            Ok(vec!["extra; missing; first; second"]), "abcd"),
        ("registration already said", vec![(vec![("a", "first"), ("b", "second")], Some((None, "second")))],
            Ok(vec!["second; first"]), "ab"),
        ("registration on an older record", vec![(vec![("a", "first"), ("c", "third")], Some((Some("c"), "extra")))],
            Ok(vec!["first; extra; third"]), "acc"),
        ("registration on an unlisted record", vec![(vec![("a", "first"), ("c", "third")], Some((Some("b"), "extra")))],
            Ok(vec!["first; extra; third"]), "acb"),
        ("twice in one list", vec![(vec![("a", "first"), ("a", "again")], None)], Ok(vec!["again; first"]), "aa"),
        ("tied records by id", vec![(vec![("b", "second"), ("e", "tied")], None)], Ok(vec!["second; tied"]), "be"),
        ("tied records by id, not input order", vec![(vec![("e", "tied"), ("b", "second")], None)],
            Ok(vec!["second; tied"]), "eb"),
        ("unusable", vec![(vec![("b", "second"), ("u", "gone")], Some((None, "extra")))],
            Err(unusable.as_str()), "bu"),
        ("already named is not repeated or looked up by the later key",
            vec![(vec![("a", "first")], None), (vec![("a", "first"), ("b", "second")], None)],
            Ok(vec!["first", "second"]), "aab"),
        ("a record under both keys has both reasons under the first",
            vec![(vec![("a", "first")], None), (vec![("a", "again"), ("b", "second")], None)],
            Ok(vec!["again; first", "second"]), "aab"),
        ("registration on the earlier key's record, beside the later key's own",
            vec![(vec![("c", "third")], None), (vec![("a", "first")], Some((Some("c"), "extra")))],
            Ok(vec!["extra; third", "first"]), "cca"),
        ("registration on the earlier key's record, alone",
            vec![(vec![("c", "third")], None), (vec![], Some((Some("c"), "extra")))],
            Ok(vec!["extra; third", ""]), "cc"),
        ("a registration's record belongs to its key when that key is first",
            vec![(vec![], Some((Some("b"), "extra"))), (vec![("b", "second")], None)],
            Ok(vec!["extra; second", ""]), "bb"),
        ("registration without a record stays on its key",
            vec![(vec![("a", "first")], None), (vec![], Some((None, "extra")))],
            Ok(vec!["first", "extra"]), "a"),
    ] {
        let keys: Vec<_> = keys.into_iter().map(|(pairs, registration)| (
            pairs.into_iter().map(|(id, reason)| (id.to_string(), reason.to_string())).collect(),
            registration.map(|(id, reason): (Option<&str>, &str)| (id.map(String::from), reason.to_string())),
        )).collect();
        let lookups = RefCell::new(String::new());
        let reasons = unread_reasons(&keys, |id| {
            lookups.borrow_mut().push_str(id);
            let time = match id {
                "a" => At(30),
                "b" | "e" => At(20),
                "c" => At(10),
                "u" => return Err(unusable.clone()),
                _ => Unreadable,
            };
            Ok(Some(StoredObservation {
                id: id.into(), test: "t".into(), key: "k".into(), time, outcome: StoredOutcome::Skip, reason: None,
            }))
        }, cjin_procedure::distinct_reasons);
        let expected = expected.map(|keys| keys.into_iter().map(String::from).collect::<Vec<_>>()).map_err(String::from);
        assert_eq!(reasons, expected, "{case}");
        assert_eq!(lookups.into_inner(), expected_lookups, "{case}: records looked up, in order");
    }
}
