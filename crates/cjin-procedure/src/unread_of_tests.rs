// codechi:test zut
use super::unread_of;
use crate::{failure::Failure, missing_record_lines::missing_record_lines, unread_line::unread_line};
use cjin_store::{DamagedRecord, Newest, Observation, RecordTime, Recorded, Registrations, StoredObservation};
use std::collections::{BTreeMap, HashMap};

fn read(id: &str, outcome: &str) -> Vec<Recorded> {
    vec![Recorded::Read(Observation { id: id.into(), outcome: outcome.into(), time: RecordTime::At(1), cjin: None, reason: None, duration_ms: None })]
}

fn damaged(id: &str, reason: &str) -> Vec<Recorded> {
    vec![Recorded::Damaged(DamagedRecord { id: id.into(), time: RecordTime::At(1), reason: reason.into() })]
}

fn check_unread(newest: Newest, histories: Vec<(&str, Vec<Recorded>)>, expected: Option<(&str, Vec<&str>)>) {
    let output = |id: &str| if id == "f" { Err("its output cannot be decoded".to_string()) } else { Ok(Some(String::new())) };
    let record = |_: &str| Err::<Option<StoredObservation>, _>("damaged".to_string());
    let regs = Registrations {
        latest_key: HashMap::from([("t".into(), newest)]),
        missing: HashMap::from([("t".into(), BTreeMap::from([("k".into(), "its inputs cannot be read".into())]))]),
        ..Registrations::default()
    };
    let observations: HashMap<(String, String), Vec<Recorded>> = histories.into_iter()
        .map(|(key, history)| (("t".into(), key.into()), history)).collect();
    let actual = unread_of("t", &regs, &observations, &output, record).unwrap().map(|unread| {
        let line = unread_line(&unread);
        let failed = [("t".into(), Failure { outcome: "unreadable".into(), result_id: None })];
        (line, missing_record_lines("node", &failed, &[unread]))
    });
    let expected = expected.map(|(line, groups)| (line.to_string(), groups.into_iter().map(String::from).collect::<Vec<String>>()));
    assert_eq!(actual, expected);
}

macro_rules! unread_rows {
    ($($name:ident: ($newest:expr, $histories:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check_unread($newest, $histories, $expected); })+
    };
}

unread_rows! {
    registration_with_readable_history: (Newest::Unusable("k".into()), vec![("k", read("p", "pass")), ("old", damaged("o", "bad date"))],
        Some(("t: result Jin cannot read (bad date; its inputs cannot be read)", vec!["node: a stored record cannot be read (bad date); it is missing, so node is not proven.", "node: a stored record cannot be read (its inputs cannot be read); it is missing, so node is not proven."]))),
    registration_with_skipped_history: (Newest::Unusable("k".into()), vec![("k", read("s", "skipped")), ("old", damaged("o", "bad date"))],
        Some(("t: result Jin cannot read (bad date; its inputs cannot be read)", vec!["node: a stored record cannot be read (bad date); it is missing, so node is not proven.", "node: a stored record cannot be read (its inputs cannot be read); it is missing, so node is not proven."]))),
    registration_with_own_damaged_record: (Newest::Unusable("k".into()), vec![("k", damaged("r", "damaged"))],
        Some(("t: result Jin cannot read (damaged; its inputs cannot be read)", vec!["node: a stored record cannot be read (damaged; its inputs cannot be read); it is missing, so node is not proven."]))),
    registration_with_own_damaged_output: (Newest::Unusable("k".into()), vec![("k", read("f", "fail"))],
        Some(("t: result Jin cannot read (its inputs cannot be read; its output cannot be decoded)", vec!["node: a stored record cannot be read (its inputs cannot be read; its output cannot be decoded); it is missing, so node is not proven."]))),
    registration_with_empty_history: (Newest::Unusable("k".into()), vec![("k", vec![])],
        Some(("t: result Jin cannot read (its inputs cannot be read)", vec!["node: a stored record cannot be read (its inputs cannot be read); it is missing, so node is not proven."]))),
    usable_newest: (Newest::Usable("k".into()), vec![("k", read("p", "pass")), ("old", damaged("o", "bad date"))],
        Some(("t: result Jin cannot read (bad date)", vec!["node: a stored record cannot be read (bad date); it is missing, so node is not proven."]))),
    nothing_unread: (Newest::Usable("k".into()), vec![("k", read("p", "pass"))], None),
    one_record_under_two_keys_is_named_once: (Newest::Usable("k".into()), vec![("a", damaged("r", "bad date")), ("b", damaged("r", "unreadable key"))],
        Some(("t: result Jin cannot read (bad date; unreadable key)", vec!["node: a stored record cannot be read (bad date; unreadable key); it is missing, so node is not proven."]))),
}
