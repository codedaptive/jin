// codechi:test zut
use crate::latch::Latch;

#[test]
fn can_write() {
    let mut failed = Vec::new();
    for (label, unusable, refused, expected) in [
        ("default", false, false, true),
        ("unusable", true, false, false),
        ("refused", false, true, false),
        ("both", true, true, false),
    ] {
        let latch = Latch::default();
        if unusable {
            latch.unusable.set("unusable".to_string()).unwrap();
        }
        if refused {
            latch.refused.set("refused".to_string()).unwrap();
        }
        let actual = latch.can_write();
        if actual != expected {
            failed.push(format!("{label}: expected {expected}, got {actual}"));
        } else {
            eprintln!("{label}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
