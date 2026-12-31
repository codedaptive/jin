// codechi:test zut
use super::{observed_answer, StoredResult};
use cjin_report::Answer;
use cjin_store::{DamagedRecord, Observation, RecordTime, Recorded};

#[test]
fn observed_answer_rows() {
    let read = |id: &str, outcome: &str, time| Recorded::Read(Observation {
        id: id.into(), outcome: outcome.into(), time: RecordTime::At(time), cjin: None, reason: None, duration_ms: None,
    });
    let damaged = |id: &str, time| Recorded::Damaged(DamagedRecord {
        id: id.into(), time, reason: "damaged".into(),
    });
    let fail = || StoredResult::Answer(Answer { outcome: "fail".into(), result_id: "f".into(), message: String::new(), reason: None });
    for (name, observed, expected) in [
        ("none", None, StoredResult::Nothing),
        ("pass", Some(vec![read("p", "pass", 1)]), StoredResult::Answer(Answer {
            outcome: "pass".into(), result_id: "p".into(), message: String::new(), reason: None,
        })),
        ("only damaged", Some(vec![damaged("d", RecordTime::At(1))]), StoredResult::Missing),
        ("unreadable date", Some(vec![read("p", "pass", 1), damaged("d", RecordTime::Unreadable)]), StoredResult::Missing),
        ("older damage", Some(vec![damaged("early", RecordTime::At(0)), read("f", "fail", 1)]), fail()),
        ("newer damage", Some(vec![damaged("early", RecordTime::At(0)), read("f", "fail", 1), damaged("late", RecordTime::At(2))]), StoredResult::Missing),
        ("tied damage", Some(vec![read("f", "fail", 1), damaged("d", RecordTime::At(1))]), StoredResult::Missing),
    ] {
        assert_eq!(observed_answer("py:a/test_x.py", observed.as_deref(), |_| Ok(Some(String::new()))), Ok(expected), "{name}");
        println!("{name}: passed");
    }
}
