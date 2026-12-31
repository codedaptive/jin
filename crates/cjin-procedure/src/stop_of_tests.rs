// codechi:test zut
use crate::stop::Stop;

#[test]
fn classifies_told_before_bound() {
    for (error, expected) in [
        ("ended because Jin was told to stop", Some(Stop::Told)),
        ("status was stopped at the bound --within gave this invocation", Some(Stop::Bound)),
        ("status was stopped at the bound --within gave this invocation because Jin was told to stop", Some(Stop::Told)),
        ("Ting is still building its index", None),
    ] {
        assert_eq!(Stop::of(error), expected, "{error}");
    }
}
