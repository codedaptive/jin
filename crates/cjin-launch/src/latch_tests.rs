// codechi:test zut
use super::Latch;

#[test]
fn latch() {
    let mut failed = Vec::new();
    for (label, unusable, refused, expected) in [
        ("default", None, None, (None, None)),
        ("unusable only", Some("store unusable for this call: x"), None, (Some("store unusable for this call: x"), None)),
        ("refused only", None, Some("store opened read-only, write refused: save_runs"),
            (None, Some("store opened read-only, write refused: save_runs"))),
    ] {
        let latch = Latch::default();
        if let Some(text) = unusable {
            latch.unusable.set(text.to_string()).unwrap();
        }
        if let Some(text) = refused {
            latch.refused.set(text.to_string()).unwrap();
        }
        let actual = (latch.unusable.get().map(String::as_str), latch.refused.get().map(String::as_str));
        if actual != expected {
            failed.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        } else {
            eprintln!("{label}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
