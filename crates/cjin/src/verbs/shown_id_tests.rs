// codechi:test zut
use super::shown_id::shown_id;
use cjin_store::{StoredObservation, StoredOutcome};
use serde_json::json;

#[test]
fn shown_id_answers_each_observation_and_read_failure() {
    let seen = |outcome| StoredObservation {
        id: "id".into(), test: "test".into(), key: "key".into(), time: 951782400000, outcome,
    };
    let result = seen(StoredOutcome::Result("fail".into()));
    let skip = seen(StoredOutcome::Skip);
    let damaged = seen(StoredOutcome::Damaged("bad output".into()));
    let usage = "4:show knows no result id.\ntool fault: usage; slower path: cjin show --help";
    let missing = "the record id of test is missing: bad output.";
    for (name, json_mode, read, expected) in [
        ("result text", false, Ok(Some(result.clone())), Ok((None, Some("output\n"), None))),
        ("result json", true, Ok(Some(result)), Ok((Some(json!({"kind":"result", "id":"id", "test":"test", "key":"key", "when":"2000-02-29T00:00:00.000Z", "outcome":"fail"})), None, None))),
        ("skip text", false, Ok(Some(skip.clone())), Ok((None, Some("id is a skip of test: the test did not run, so it has no result.\n"), None))),
        ("skip json", true, Ok(Some(skip)), Ok((Some(json!({"kind":"skip", "id":"id", "test":"test", "key":"key", "when":"2000-02-29T00:00:00.000Z"})), None, None))),
        ("damaged text", false, Ok(Some(damaged.clone())), Err(missing)),
        ("damaged json", true, Ok(Some(damaged)), Ok((Some(json!({"kind":"missing", "id":"id", "test":"test", "key":"key", "when":"2000-02-29T00:00:00.000Z", "reason":"bad output"})), None, Some(missing)))),
        ("not found text", false, Ok(None), Err(usage)),
        ("not found json", true, Ok(None), Ok((Some(json!({"kind":"not-found", "id":"id"})), None, Some(usage)))),
        ("plain error json", true, Err("offline".into()), Ok((Some(json!({"kind":"store-unusable", "reason":"offline"})), None, Some("the stored output of result id cannot be read (offline).")))),
        ("unusable", true, Err("store unusable for this call: locked".into()), Err("store unusable for this call: locked")),
    ] {
        let actual = shown_id("id", json_mode, read, &|| Ok(Some("output".into())));
        match expected {
            Err(fault) => assert_eq!(actual, Err(fault.to_string()), "{name}"),
            Ok((object, text, fault)) => {
                let (output, actual_fault) = actual.unwrap_or_else(|e| panic!("{name}: {e}"));
                assert_eq!(actual_fault.as_deref(), fault, "{name}");
                if let Some(object) = object {
                    assert!(output.ends_with('\n') && !output.strip_suffix('\n').unwrap().ends_with('\n'), "{name}");
                    let parsed: serde_json::Value = serde_json::from_str(&output).unwrap_or_else(|e| panic!("{name}: {e}"));
                    assert_eq!(parsed, object, "{name}");
                } else {
                    assert_eq!(Some(output.as_str()), text, "{name}");
                }
            }
        }
    }
}
