// codechi:test zut
use crate::DefaultBase;

#[test]
fn default_base_line() {
    for (kind, base, expected) in [
        (DefaultBase::ForkPoint, "abc1234", Some("no upstream: taken against the fork point from develop (abc1234); give --base <rev> to take another")),
        (DefaultBase::Head, "abc1234", Some("no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work")),
        (DefaultBase::None, "abc1234", None),
    ] {
        assert_eq!(kind.line(base).as_deref(), expected, "{kind:?}");
    }
}
