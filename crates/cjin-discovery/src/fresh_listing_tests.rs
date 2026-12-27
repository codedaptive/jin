// codechi:test zut
use crate::{fresh_listing::fresh_listing, Refused};
use cjin_runner::{Discovery, ListingError, StopKind};

#[test]
fn fresh_listing_rows() {
    for (name, stop, succeeds) in [
        ("stop wins over changed", Some(StopKind::Ended), false),
        ("changed without a stop passes on", None, false),
        ("ok passes on", None, true),
    ] {
        let mut refused = Refused::default();
        let error = ListingError::Pending {
            message: "a/x.py changed while Listing a ran. Prove again when nothing is editing the tree.".into(),
            tracer_fault: false, tests: vec!["py:a/test_one.py::test_one".into()], stop, fault: None,
            changed: Some("a/x.py".into()),
        };
        let result = fresh_listing(&mut refused, "py:a", || {
            if succeeds { Ok(Discovery::default()) } else { Err(Box::new(error.clone())) }
        });
        match name {
            "stop wins over changed" => {
                assert!(result.is_none(), "{name}");
                assert_eq!(refused.stopped.as_ref().map(|(_, _, kind)| *kind), Some(StopKind::Ended), "{name}");
                assert!(refused.unkept.is_empty(), "{name}");
            }
            "changed without a stop passes on" => {
                assert!(matches!(result, Some(Err(passed)) if *passed == error), "{name}");
                assert!(refused.stopped.is_none(), "{name}");
                assert!(refused.failed.is_empty(), "{name}");
            }
            "ok passes on" => assert!(matches!(result, Some(Ok(_))), "{name}"),
            _ => unreachable!(),
        }
    }
}
