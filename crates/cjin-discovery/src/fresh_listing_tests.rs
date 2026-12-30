// codechi:test zut
use crate::{fresh_listing::fresh_listing, Refused};
use cjin_rows::{Row, WT};
use cjin_runner::{Discovery, ListingError, StopKind, Unkept};
use std::time::Instant;

#[test]
fn fresh_listing_rows() {
    let changed = |stop| ListingError::Pending {
        message: "a/x.py changed while Listing a ran; tests left: py:a/test_one.py::test_one (1).".into(),
        tracer_reason: None, tests: vec!["py:a/test_one.py::test_one".into()], stop, faults: vec![],
        unkept: Some(Unkept::Changed("a/x.py".into())),
    };
    let fault = cjin_runner::MetFault::new("pytest", "collect", "failed", "tool-missing", std::time::Instant::now());
    let later = cjin_runner::MetFault::new("pytest", "run", "wait failed", "wait-error", fault.met + std::time::Duration::from_millis(1));
    let (temp_fault, temp_cause) = cjin_cases::ToolFault::no_temp_folder(
        std::path::Path::new("/tmp/x"), &std::io::Error::other("Not a directory"),
    );
    let temp = cjin_runner::MetFault { fault: temp_fault, cause: temp_cause, met: fault.met };
    let untraced = |faults| ListingError::Pending {
        message: "listing stopped".into(), tracer_reason: Some("trace unavailable".into()), tests: vec![], stop: Some(StopKind::Ended), faults,
        unkept: None,
    };
    for (name, error) in [
        ("stopped untraced with a fault", Some(untraced(vec![fault.clone()]))),
        ("stopped untraced without a fault", Some(untraced(vec![]))),
        ("stop wins over changed", Some(changed(Some(StopKind::Ended)))),
        ("changed untraced with ordered faults", Some(ListingError::Pending {
            message: "a/x.py changed while Listing a ran".into(), tracer_reason: Some("trace unavailable".into()),
            tests: vec![], stop: Some(StopKind::Ended), faults: vec![temp.clone(), later.clone()],
            unkept: Some(Unkept::Changed("a/x.py".into())),
        })),
        ("changed without a stop passes on", Some(changed(None))),
        ("fatal passes on", Some(ListingError::Fatal("listing failed".into()))),
        ("failed passes on", Some(ListingError::Failed {
            message: "listing failed".into(), reads: vec![Row::new(WT, "a/x.py", "1")],
        })),
        ("ok passes on", None),
    ] {
        let mut refused = Refused::default();
        let (before, mut listing_at) = (Instant::now(), None);
        let result = fresh_listing(&mut refused, "py:a", || {
            listing_at = Some(Instant::now());
            match error.clone() {
                Some(error) => Err(Box::new(error)),
                None => Ok(Discovery::default()),
            }
        });
        if let Some((started, _)) = &result {
            assert!(before <= started.1 && listing_at.is_some_and(|at| started.1 <= at), "{name}");
        }
        match name {
            "stopped untraced with a fault" | "stopped untraced without a fault" => {
                assert!(result.is_none(), "{name}");
                assert_eq!(refused.tracer_faulted, ["py:a"], "{name}");
                assert_eq!(refused.failed, ["py:a"], "{name}");
                assert!(refused.findings.is_empty(), "{name}");
                let faults = if name == "stopped untraced with a fault" { vec![fault.clone()] } else { vec![] };
                assert_eq!(refused.met_faults, faults, "{name}");
            }
            "changed untraced with ordered faults" => {
                assert!(result.is_none(), "{name}");
                assert_eq!(refused.tracer_faulted, ["py:a"], "{name}");
                assert_eq!(refused.met_faults, [temp.clone(), later.clone()], "{name}");
                assert!(refused.unkept.is_empty(), "{name}");
            }
            "stop wins over changed" => {
                assert!(refused.tracer_faulted.is_empty(), "{name}");
                assert!(result.is_none(), "{name}");
                assert_eq!(refused.stopped.as_ref().map(|(_, _, kind)| *kind), Some(StopKind::Ended), "{name}");
                assert!(refused.unkept.is_empty(), "{name}");
            }
            "changed without a stop passes on" | "fatal passes on" | "failed passes on" => {
                assert!(matches!(result, Some((_, Err(passed))) if Some(passed.as_ref()) == error.as_ref()), "{name}");
                assert!(refused.stopped.is_none(), "{name}");
                assert!(refused.failed.is_empty(), "{name}");
            }
            "ok passes on" => assert!(matches!(result, Some((_, Ok(_)))), "{name}"),
            _ => unreachable!(),
        }
    }
}
