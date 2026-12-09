use serde_json::json;

use super::OutsideState;

#[test]
fn each_kind_has_its_json_words_and_reads_back_equal() {
    let rows = [
        (OutsideState::File { digest: "d1".into() }, json!({"kind": "file", "digest": "d1"})),
        (OutsideState::Folder { digest: "d2".into() }, json!({"kind": "folder", "digest": "d2"})),
        (
            OutsideState::Checkout { commit: "abc".into(), changes_digest: "e3".into() },
            json!({"kind": "checkout", "commit": "abc", "changes_digest": "e3"}),
        ),
        (OutsideState::Absent, json!({"kind": "absent"})),
    ];
    for (state, words) in rows {
        assert_eq!(serde_json::to_value(&state).unwrap(), words, "{state:?}");
        assert_eq!(serde_json::from_value::<OutsideState>(words).unwrap(), state);
    }
}
