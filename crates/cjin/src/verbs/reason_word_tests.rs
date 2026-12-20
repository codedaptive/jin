// codechi:test zut
use super::not_known_reason::Reason;

#[test]
fn word() {
    for (reason, expected) in [
        (Reason::Never, "never"),
        (Reason::Changed, "changed"),
        (Reason::NotChecked, "not-checked"),
        (Reason::StoreUnusable, "store-unusable"),
    ] {
        assert_eq!(reason.word(), expected, "{reason:?}");
    }
}
