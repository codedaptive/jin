// codechi:test zut
use super::observation_read::observation_read;
use cjin_store::{StoredObservation, StoredOutcome};

#[test]
fn observation_read_distinguishes_missing_unusable_and_damaged_records() {
    let observation = StoredObservation {
        id: "id".into(), test: "test".into(), key: "key".into(), time: 1,
        outcome: StoredOutcome::Result("fail".into()),
    };
    for (name, read, expected) in [
        ("present", Ok(Some(observation.clone())), Ok(observation.clone())),
        ("missing", Ok(None), Err("4:show knows no result id.\ntool fault: usage; slower path: cjin show --help".into())),
        ("unusable", Err("store unusable for this call: locked".into()), Err("store unusable for this call: locked".into())),
        ("damaged", Err("bad output".into()), Err("the stored output of result id cannot be read (bad output).".into())),
    ] {
        assert_eq!(observation_read("id", read), expected, "{name}");
    }
}
