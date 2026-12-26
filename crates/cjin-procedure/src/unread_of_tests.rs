// codechi:test zut
use super::unread_of;
use crate::{keys_judged::keys_judged, unread_line::unread_line};
use cjin_store::{MissingHistory, Newest, Observation, Observed, RecordTime, Registrations};
use std::collections::{BTreeMap, HashMap};

#[test]
fn an_unusable_newest_keys_reason_is_named_unless_its_own_records_name_one() {
    let readable = || Observed::Read(vec![Observation {
        id: "p".into(), outcome: "pass".into(), time: RecordTime::At(1), cjin: None,
    }]);
    let skipped = || Observed::Read(vec![Observation {
        id: "s".into(), outcome: "skipped".into(), time: RecordTime::At(1), cjin: None,
    }]);
    let damaged = |id: &str, reason: &str| Observed::Missing(MissingHistory {
        unread: vec![(id.into(), reason.into())], readable: vec![],
    });
    let failed = || Observed::Read(vec![Observation {
        id: "f".into(), outcome: "fail".into(), time: RecordTime::At(1), cjin: None,
    }]);
    let output = |id: &str| if id == "f" { Err("its output cannot be decoded".to_string()) } else { Ok(Some(String::new())) };
    let record = |id: &str| if id == "gone" { Ok(None) } else { Err("damaged".to_string()) };
    let empty = || Observed::Missing(MissingHistory { unread: vec![], readable: vec![] });
    let unusable = || Newest::Unusable("k".into());
    let usable = || Newest::Usable("k".into());
    for (case, newest, histories, expected) in [
        ("unusable with a readable history", unusable(), vec![("k", readable()), ("old", damaged("o", "bad date"))],
            Some((Some("its inputs cannot be read"), vec![vec!["bad date"]],
                "t: result Jin cannot read (its inputs cannot be read; bad date)"))),
        ("unusable with a readable history that answers nothing", unusable(), vec![("k", skipped()), ("old", damaged("o", "bad date"))],
            Some((Some("its inputs cannot be read"), vec![vec!["bad date"]],
                "t: result Jin cannot read (its inputs cannot be read; bad date)"))),
        ("unusable whose own record is damaged", unusable(), vec![("k", damaged("r", "damaged"))],
            Some((None, vec![vec!["damaged"]], "t: result Jin cannot read (damaged)"))),
        ("unusable whose own record is gone", unusable(), vec![("k", damaged("gone", "bad date"))],
            Some((Some("its inputs cannot be read"), vec![], "t: result Jin cannot read (its inputs cannot be read)"))),
        ("unusable with an empty missing history", unusable(), vec![("k", empty())],
            Some((Some("its inputs cannot be read"), vec![], "t: result Jin cannot read (its inputs cannot be read)"))),
        ("unusable whose own failure has a damaged output", unusable(), vec![("k", failed())],
            Some((None, vec![vec!["its output cannot be decoded"]], "t: result Jin cannot read (its output cannot be decoded)"))),
        ("usable newest", usable(), vec![("k", readable()), ("old", damaged("o", "bad date"))],
            Some((None, vec![vec!["bad date"]], "t: result Jin cannot read (bad date)"))),
        ("nothing unread", usable(), vec![("k", readable())], None),
    ] {
        let regs = Registrations {
            latest_key: HashMap::from([("t".into(), newest)]),
            missing: HashMap::from([("t".into(), BTreeMap::from([("k".into(), "its inputs cannot be read".into())]))]),
            ..Registrations::default()
        };
        let observations: HashMap<(String, String), Observed> = histories.into_iter()
            .map(|(key, history)| (("t".into(), key.into()), history)).collect();
        let (_, unanswered) = keys_judged("t", &observations, output, record).unwrap();
        let unread = unread_of("t", &regs, &unanswered, &output, record).unwrap()
            .map(|unread| (unread.newest.clone(), unread.records.clone(), unread_line(&unread)));
        let expected = expected.map(|(newest, records, line): (Option<&str>, Vec<Vec<&str>>, &str)| (
            newest.map(String::from),
            records.into_iter().map(|reasons| reasons.into_iter().map(String::from).collect::<Vec<_>>()).collect::<Vec<_>>(),
            line.to_string(),
        ));
        assert_eq!(unread, expected, "{case}");
    }
}
