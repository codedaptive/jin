// codechi:test zut
use crate::required_fields::required_fields;
use cjin_ting::NotReady::Incomplete;

#[test]
fn fields_left_out_or_late() {
    let present = &[("a", false)][..];
    let absent = &[("a", true), ("b", true)][..];
    for (fields, late, expected) in [
        (present, &[][..], Ok(())),
        (absent, &[][..], Err(Incomplete("ccting x left out: a, b".into()))),
        (absent, &["b"][..], Err(Incomplete("ccting x did not read in time: b; left out: a".into()))),
        (present, &["c"][..], Err(Incomplete("ccting x did not read in time: c".into()))),
    ] {
        assert_eq!(required_fields("x", fields, late), expected, "fields={fields:?}, late={late:?}");
    }
}
