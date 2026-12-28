// codechi:test zut
use crate::{fresh_listing::fresh_listing, Refused};
use cjin_rows::{Row, WT};
use cjin_runner::{Discovery, ListingError, StopKind};

#[test]
fn fresh_listing_rows() {
    let changed = |stop| ListingError::Pending {
        message: "a/x.py changed while Listing a ran; tests left: py:a/test_one.py::test_one (1).".into(),
        tracer_fault: false, tests: vec!["py:a/test_one.py::test_one".into()], stop, fault: None,
        changed: Some("a/x.py".into()),
    };
    for (name, error) in [
        ("stop wins over changed", Some(changed(Some(StopKind::Ended)))),
        ("changed without a stop passes on", Some(changed(None))),
        ("fatal passes on", Some(ListingError::Fatal("listing failed".into()))),
        ("failed passes on", Some(ListingError::Failed {
            message: "listing failed".into(), reads: vec![Row::new(WT, "a/x.py", "1")],
        })),
        ("ok passes on", None),
    ] {
        let mut refused = Refused::default();
        let result = fresh_listing(&mut refused, "py:a", || match error.clone() {
            Some(error) => Err(Box::new(error)),
            None => Ok(Discovery::default()),
        });
        match name {
            "stop wins over changed" => {
                assert!(result.is_none(), "{name}");
                assert_eq!(refused.stopped.as_ref().map(|(_, _, kind)| *kind), Some(StopKind::Ended), "{name}");
                assert!(refused.unkept.is_empty(), "{name}");
            }
            "changed without a stop passes on" | "fatal passes on" | "failed passes on" => {
                assert!(matches!(result, Some(Err(passed)) if Some(passed.as_ref()) == error.as_ref()), "{name}");
                assert!(refused.stopped.is_none(), "{name}");
                assert!(refused.failed.is_empty(), "{name}");
            }
            "ok passes on" => assert!(matches!(result, Some(Ok(_))), "{name}"),
            _ => unreachable!(),
        }
    }
}
