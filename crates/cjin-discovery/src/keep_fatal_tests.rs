// codechi:test zut
use crate::Refused;

#[test]
fn keep_fatal_rows() {
    let rows = [
        (None, "1:x", "1:x"),
        (None, "4:f", "4:f"),
        (Some("4:f"), "1:x", "1:x"),
        (Some("1:x"), "1:y", "1:x"),
        (Some("1:x"), "4:f", "1:x"),
        (Some("4:f"), "4:g", "4:f"),
    ];
    let mut failures = Vec::new();
    for (before, cause, expected) in rows {
        let mut refused = Refused { fatal: before.map(str::to_owned), ..Default::default() };
        refused.keep_fatal(cause.to_owned());
        if refused.fatal.as_deref() != Some(expected) {
            failures.push(format!("{before:?} then {cause}: expected {expected}, got {:?}", refused.fatal));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
