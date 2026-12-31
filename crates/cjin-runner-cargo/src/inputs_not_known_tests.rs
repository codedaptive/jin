// codechi:test zut
use super::inputs_not_known;
use std::path::Path;

#[test]
fn reports_programs_in_order_and_why_inputs_are_not_known() {
    for (programs, why, expected) in [
        (vec![Path::new("target/suite-a")], "dep-info is gone", "target/suite-a (inputs not known): dep-info is gone"),
        (vec![Path::new("target/suite-b"), Path::new("target/suite-a")], "missing", "target/suite-b, target/suite-a (inputs not known): missing"),
    ] {
        assert_eq!(inputs_not_known(&programs, why), expected);
    }
}
