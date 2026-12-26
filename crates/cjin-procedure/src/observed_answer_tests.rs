// codechi:test zut
use super::{observed_answer, Observed, StoredResult};
use cjin_report::Answer;
use cjin_store::{MissingHistory, Observation, RecordTime, StoredObservation, StoredOutcome};

#[test]
fn observed_answer_rows() {
    let pass = Observation { id: "p".into(), outcome: "pass".into(), time: RecordTime::At(1), cjin: None };
    for (observed, expected) in [
        (None, StoredResult::Nothing),
        (Some(Observed::Read(vec![pass.clone()])), StoredResult::Answer(Answer {
            outcome: "pass".into(), result_id: "p".into(), message: "".into(),
        })),
        (Some(Observed::Missing(MissingHistory { unread: vec![], readable: vec![] })), StoredResult::Missing),
        (Some(Observed::Missing(MissingHistory {
            unread: vec![("a".into(), "bad date".into())],
            readable: vec![pass],
        })), StoredResult::Missing),
    ] {
        assert_eq!(observed_answer(observed.as_ref(), |_| Ok(Some(String::new())), |_| Err("bad date".into())), Ok(expected), "{observed:?}");
    }
}

#[test]
fn a_readable_failure_answers_only_when_newer_than_every_unread_record() {
    let fail = || StoredResult::Answer(Answer { outcome: "fail".into(), result_id: "f".into(), message: "".into() });
    for (unread, expected) in [
        (vec!["early"], fail()),
        (vec!["late", "early"], StoredResult::Missing),
        (vec!["early", "late"], StoredResult::Missing),
        (vec!["gone"], fail()),
    ] {
        let history = Observed::Missing(MissingHistory {
            unread: unread.iter().map(|id| ((*id).into(), "damaged".into())).collect(),
            readable: vec![Observation { id: "f".into(), outcome: "fail".into(), time: RecordTime::At(1), cjin: None }],
        });
        let answer = observed_answer(Some(&history), |_| Ok(Some(String::new())), |id| Ok((id != "gone").then(|| StoredObservation {
            id: id.into(), test: "t".into(), key: "k".into(), time: RecordTime::At(if id == "late" { 2 } else { 0 }),
            outcome: StoredOutcome::Damaged("damaged".into()),
        })));
        assert_eq!(answer, Ok(expected), "{unread:?}");
    }
}
