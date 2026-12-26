// codechi:test zut
use super::observation_read;
use cjin_store::{StoredObservation, StoredOutcome, Unusable};

#[test]
fn observation_read_separates_unknown_ids_from_store_errors() {
    let record = StoredObservation {
        id: "r1".into(), test: "p:t".into(), key: "k".into(), time: cjin_store::RecordTime::At(1), outcome: StoredOutcome::Skip, reason: None,
    };
    assert_eq!(observation_read("r1", Ok(Some(record.clone()))), Ok(record));
    for (read, expected) in [
        (Ok(None), "4:show knows no result r1.\ntool fault: usage; slower path: cjin show --help"),
        (Err(Unusable::new("offline").into()), "store unusable for this call: offline"),
        (Err("boom".into()), "4:boom\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"),
    ] {
        assert_eq!(observation_read("r1", read).unwrap_err(), expected);
    }
}
