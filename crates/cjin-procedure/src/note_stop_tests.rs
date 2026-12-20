// codechi:test zut
use crate::note_stop::note_stop;

#[test]
fn records_the_cause_once() {
    let mut not_run = Vec::new();
    for (row, text, expected) in [
        ("prefixed", "ting:4:listing stopped", ["listing stopped"]),
        ("repeated", "ting:4:listing stopped", ["listing stopped"]),
    ] {
        note_stop(&mut not_run, text);
        assert_eq!(not_run, expected, "{row}");
    }
}
