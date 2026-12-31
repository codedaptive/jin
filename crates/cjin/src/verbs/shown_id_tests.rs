// codechi:test zut
use super::shown_id::shown_id;
use cjin_store::{StoredObservation, StoredOutcome, Unusable};

#[test]
fn shown_id_reads_output_only_for_results() {
    let result = || Some(StoredOutcome::Result("fail".into()));
    let usage = "4:show knows no result r1.\ntool fault: usage; slower path: cjin show --help";
    for (outcome, output, expected) in [
        (result(), Some(Ok(Some("boom".into()))), Ok("boom\n")),
        (Some(StoredOutcome::Skip), None, Ok("r1 is a skip of p:t: the test did not run, so it has no output.\n")),
        (Some(StoredOutcome::Damaged("bad bytes".into())), None, Ok("the record r1 of p:t is missing: bad bytes.\n")),
        (result(), Some(Err("gone".into())), Ok("the record r1 of p:t is missing: gone.\n")),
        (result(), Some(Ok(None)), Err(usage)),
        (result(), Some(Err(Unusable::new("offline").into())), Err("store unusable for this call: offline")),
        (None, None, Err(usage)),
    ] {
        let read = outcome.map(|outcome| StoredObservation {
            id: "r1".into(), test: "p:t".into(), key: "k".into(), time: cjin_store::RecordTime::At(1), outcome, reason: None,
        });
        let actual = shown_id("r1", Ok(read), &|| output.clone().unwrap());
        assert_eq!(actual, expected.map(String::from).map_err(String::from), "{output:?}");
    }
}
