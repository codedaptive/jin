// codechi:test zut
use super::timed_unread;
use crate::RecordTime::{At, Unreadable};
use crate::{StoredObservation, StoredOutcome, Unusable};

fn stored(id: &str, time: i64) -> StoredObservation {
    StoredObservation {
        id: id.into(), test: "t".into(), key: "k".into(), time: At(time), outcome: StoredOutcome::Damaged("bad".into()),
        reason: None,
    }
}

#[test]
fn timed_unread_times_each_record_in_input_order() {
    let unusable = Unusable::new("x").to_string();
    for (case, unread, expected) in [
        ("empty", vec![], Ok(vec![])),
        ("missing, read, read error", vec![("a", "missing"), ("b", "bad"), ("c", "lost")], Ok(vec![
            (Unreadable, "a", "missing"), (At(5), "b", "bad"), (Unreadable, "c", "lost"),
        ])),
        ("input order kept", vec![("b", "bad"), ("d", "older")], Ok(vec![(At(5), "b", "bad"), (At(2), "d", "older")])),
        ("unusable stops the lookup", vec![("b", "bad"), ("u", "gone"), ("a", "missing")], Err(unusable.as_str())),
    ] {
        let unread: Vec<(String, String)> = unread.into_iter().map(|(id, reason)| (id.into(), reason.into())).collect();
        let answer = timed_unread(&unread, |id| match id {
            "a" => Ok(None),
            "b" => Ok(Some(stored(id, 5))),
            "d" => Ok(Some(stored(id, 2))),
            "u" => Err(unusable.clone()),
            _ => Err("read error".into()),
        });
        let expected = expected.map(|rows| rows.into_iter().map(|(time, id, reason)| (time, id.into(), reason.into())).collect::<Vec<_>>())
            .map_err(String::from);
        assert_eq!(answer, expected, "{case}");
    }
}
