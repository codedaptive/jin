// codechi:test zut
use super::missing_unread::missing_unread;
use cjin_store::{MissingHistory, Observation, RecordTime, Unusable};

#[test]
fn missing_history_keeps_existing_pairs_and_adds_only_unreadable_outputs() {
    let history = MissingHistory {
        unread: vec![("new".into(), "unknown outcome".into())],
        readable: vec![Observation {
            time: RecordTime::At(10), id: "old".into(), outcome: "error".into(), cjin: None,
        }],
    };
    for (case, output, expected) in [
        ("readable", Ok(Some("failed".into())), Ok(vec![("new".into(), "unknown outcome".into())])),
        ("unreadable", Err("bad output".into()), Ok(vec![
            ("new".into(), "unknown outcome".into()), ("old".into(), "bad output".into()),
        ])),
        ("unusable", Err(Unusable::new("fault").to_string()), Err("store unusable for this call: fault".into())),
    ] {
        assert_eq!(missing_unread(&history, |_| output.clone()), expected, "{case}");
    }
}
