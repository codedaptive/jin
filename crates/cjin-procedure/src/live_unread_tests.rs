// codechi:test zut
use super::live_unread;
use cjin_store::{RecordTime, StoredObservation, StoredOutcome, Unusable};

#[test]
fn a_gone_record_is_dropped_and_every_other_keeps_its_time() {
    let unusable = Unusable::new("deadline").to_string();
    for (case, ids, expected) in [
        ("gone among live", vec!["1", "gone", "3"], Ok(vec![(RecordTime::At(1), "1"), (RecordTime::At(3), "3")])),
        ("only gone", vec!["gone"], Ok(vec![])),
        ("damaged", vec!["damaged", "gone"], Ok(vec![(RecordTime::Unreadable, "damaged")])),
        ("unusable store", vec!["1", "unusable"], Err(unusable.clone())),
    ] {
        let unread: Vec<(String, String)> = ids.into_iter().map(|id| (id.into(), "bad".into())).collect();
        let live = live_unread(&unread, |id| match id {
            "gone" => Ok(None),
            "damaged" => Err("bad date".into()),
            "unusable" => Err(unusable.clone()),
            _ => Ok(Some(StoredObservation {
                id: id.into(), test: "t".into(), key: "k".into(), time: RecordTime::At(id.parse().unwrap()),
                outcome: StoredOutcome::Damaged("bad".into()), reason: None,
            })),
        });
        let expected = expected.map(|rows| rows.into_iter()
            .map(|(time, id)| (time, id.to_string(), "bad".to_string())).collect::<Vec<_>>());
        assert_eq!(live, expected, "{case}");
    }
}
