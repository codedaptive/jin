// codechi:test zut
use crate::store_call::StoreCall;
use cjin_store::{ReadOnlyRefusal, Unusable};

#[test]
fn refused_first() {
    for (actions, expected) in [
        (&[][..], false),
        (&["refuse"][..], true),
        (&["missing", "refuse"][..], false),
        (&["heard", "refuse"][..], false),
        (&["refuse", "missing", "refuse"][..], true),
        (&["missing", "refuse", "refuse"][..], false),
    ] {
        let call = StoreCall::saying(|_| {});
        for action in actions {
            match *action {
                "missing" => call.missing("earlier"),
                "heard" => { call.heard(&Unusable::new("earlier").to_string()); }
                "refuse" => { call.refuse(&ReadOnlyRefusal::new("x").to_string()); }
                _ => unreachable!(),
            }
        }
        assert_eq!(call.refused_first(), expected, "{actions:?}");
    }
}
