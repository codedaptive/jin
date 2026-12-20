// codechi:test zut
use super::observation_read::observation_read;
use cjin_store::{StoredObservation, StoredOutcome};
use serde_json::json;

#[test]
fn observation_read_distinguishes_present_missing_and_store_errors() {
    let observation = StoredObservation {
        id: "id".into(), test: "test".into(), key: "key".into(), time: 1,
        outcome: StoredOutcome::Result("fail".into()),
    };
    for (name, read, expected) in [
        ("present", Ok(Some(observation.clone())), Ok(Ok(observation.clone()))),
        ("not found", Ok(None), Ok(Err((json!({"kind":"not-found", "id":"id"}), "4:show knows no result id.\ntool fault: usage; slower path: cjin show --help".into())))),
        ("unusable", Err("store unusable for this call: locked".into()), Err("store unusable for this call: locked".into())),
        ("plain error", Err("bad output".into()), Ok(Err((json!({"kind":"store-unusable", "reason":"bad output"}), "the stored output of result id cannot be read (bad output).".into())))),
    ] {
        assert_eq!(observation_read("id", read), expected, "{name}");
    }
}
