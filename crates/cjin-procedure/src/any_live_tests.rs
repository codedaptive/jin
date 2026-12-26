// codechi:test zut
use super::any_live;
use cjin_store::{MissingHistory, Observation, Observed, RecordTime};

#[test]
fn a_key_is_live_while_one_of_its_records_is_not_gone() {
    let rows = |ids: &[&str]| ids.iter().map(|id| Observation {
        id: (*id).into(), outcome: "skipped".into(), time: RecordTime::At(1), cjin: None,
    }).collect::<Vec<_>>();
    let read = |ids: &[&str]| Some(Observed::Read(rows(ids)));
    let missing = |unread: &[&str], readable: &[&str]| Some(Observed::Missing(MissingHistory {
        unread: unread.iter().map(|id| ((*id).into(), "bad".into())).collect(), readable: rows(readable),
    }));
    for (case, observed, expected) in [
        ("no history", None, false),
        ("only gone", read(&["gone"]), false),
        ("one live", read(&["gone", "live"]), true),
        ("a damaged output", read(&["damaged"]), true),
        ("empty missing history", missing(&[], &[]), false),
        ("missing, all gone", missing(&["gone"], &["gone"]), false),
        ("missing, live readable", missing(&["gone"], &["live"]), true),
        ("missing, live unread", missing(&["damaged"], &["gone"]), true),
    ] {
        let live = any_live(observed.as_ref(), |id| match id {
            "gone" => Ok(None),
            "damaged" => Err("no output".into()),
            _ => Ok(Some(String::new())),
        }, |id| if id == "gone" { Ok(None) } else { Err("bad date".into()) });
        assert_eq!(live, expected, "{case}");
    }
}
