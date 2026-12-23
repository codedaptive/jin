// codechi:test zut
use super::Unusable;

#[test]
fn of() {
    for (reason, expected) in [
        ("lost", "store unusable for this call: lost"),
        ("x: y", "store unusable for this call: x: y"),
        ("", "store unusable for this call: "),
    ] {
        let message = String::from(Unusable::new(reason));
        assert_eq!(message, expected);
        for prefix in ["", "4:"] {
            assert_eq!(Unusable::of(&format!("{prefix}{message}")).unwrap().reason, reason);
        }
    }
    assert_eq!(Unusable::of("4:database error: lost"), None);
}
