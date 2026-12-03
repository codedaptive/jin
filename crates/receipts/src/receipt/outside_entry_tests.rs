use super::{OutsideEntry, OutsideState};

#[test]
fn its_json_words_are_the_entry_and_its_state() {
    let entry = OutsideEntry { entry: "../lab".into(), state: OutsideState::Absent };
    let words = r#"{"entry":"../lab","state":{"kind":"absent"}}"#;
    assert_eq!(serde_json::to_string(&entry).unwrap(), words);
    assert_eq!(serde_json::from_str::<OutsideEntry>(words).unwrap(), entry);
}
