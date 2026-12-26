// codechi:test zut
use super::unread_reasons::unread_reasons;
use cjin_store::{RecordTime::*, StoredObservation, StoredOutcome, Unusable};

#[test]
fn unread_reasons_are_newest_first_once_each_with_the_registration_first() {
    let unusable = Unusable::new("late").to_string();
    for (case, pairs, registration, already, expected) in [
        ("newest first, an unreadable time newest, each once",
            vec![("a", "first"), ("b", "second"), ("c", "first"), ("d", "missing")], Some("extra"), vec![],
            Ok("extra; missing; first; second")),
        ("registration already said", vec![("a", "first"), ("b", "second")], Some("second"), vec![], Ok("second; first")),
        ("already named", vec![("a", "first"), ("b", "second")], None, vec!["a"], Ok("second")),
        ("named earlier in the list", vec![("a", "first"), ("a", "again")], None, vec![], Ok("again; first")),
        ("tied records by id", vec![("b", "second"), ("e", "tied")], None, vec![], Ok("second; tied")),
        ("tied records by id, not input order", vec![("e", "tied"), ("b", "second")], None, vec![], Ok("second; tied")),
        ("named is not looked up", vec![("u", "gone"), ("b", "second")], None, vec!["u"], Ok("second")),
        ("unusable", vec![("b", "second"), ("u", "gone")], Some("extra"), vec![], Err(unusable.as_str())),
    ] {
        let pairs: Vec<_> = pairs.into_iter().map(|(id, reason)| (id.to_string(), reason.to_string())).collect();
        let mut named = already.into_iter().map(String::from).collect();
        let reasons = unread_reasons(&pairs, registration, &mut named, |id| {
            let time = match id {
                "a" => At(30),
                "b" | "e" => At(20),
                "c" => At(10),
                "u" => return Err(unusable.clone()),
                _ => Unreadable,
            };
            Ok(Some(StoredObservation {
                id: id.into(), test: "t".into(), key: "k".into(), time, outcome: StoredOutcome::Skip,
            }))
        });
        assert_eq!(reasons.as_deref().map_err(String::as_str), expected, "{case}");
        assert!(pairs.iter().all(|(id, _)| named.contains(id)), "{case}: every id is named");
    }
}
