use super::outside_entries::outside_entries;
use receipts::{OutsideEntry, OutsideState};
use runners::InputState;

#[test]
fn outside_entries_keeps_each_entry_and_its_state_in_order() {
    // Each row: case, the state runners reads, the state the receipt holds.
    let rows: [(&str, InputState, OutsideState); 4] = [
        ("a file", InputState::File { digest: "f1".into() }, OutsideState::File { digest: "f1".into() }),
        ("a folder", InputState::Folder { digest: "d2".into() }, OutsideState::Folder { digest: "d2".into() }),
        (
            "a checkout",
            InputState::Checkout { commit: "c3".into(), changes_digest: "x4".into() },
            OutsideState::Checkout { commit: "c3".into(), changes_digest: "x4".into() },
        ),
        ("nothing there", InputState::Absent, OutsideState::Absent),
    ];
    for (case, read, held) in rows.clone() {
        let entries = outside_entries(vec![runners::OutsideState { entry: "../dep".into(), state: read }]);
        assert_eq!(entries, vec![OutsideEntry { entry: "../dep".into(), state: held }], "{case}");
    }
    let all = outside_entries(
        rows.iter().map(|(case, read, _)| runners::OutsideState { entry: (*case).into(), state: read.clone() }).collect(),
    );
    let order: Vec<&str> = all.iter().map(|entry| entry.entry.as_str()).collect();
    assert_eq!(order, vec!["a file", "a folder", "a checkout", "nothing there"], "the declared order");
}
