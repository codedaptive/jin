// codechi:test zut
use cjin_discovery::Refused;
use cjin_runner::{MetFault, RunFault, StopKind};
use std::time::{Duration, Instant};

#[test]
fn stop_is_outranked_by_faults_met_before_it() {
    let mut failures = Vec::new();
    for kind in [StopKind::Refused, StopKind::Ended, StopKind::Bound] {
        for (case, met_faults, faulted, failed, expected, expected_said) in [
            ("stop only", &[] as &[(i64, &str, &str, &str, &str)], false, false, None, &[] as &[&str]),
            ("failed root only", &[], false, true, None, &["named py:a", "named py:c"]),
            ("failed root and late", &[(1, "python", "python -m pytest", "not installed", "tool-missing")], false, true, None, &["named py:a", "named py:c", "python: python -m pytest: not installed", "tool fault: tool-missing; slower path: python installed, then the same command"]),
            ("met before stop", &[(-1, "python", "python -m pytest", "not installed", "tool-missing")], false, false, Some("4:<stop text>\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"), &[]),
            ("met at stop", &[(0, "python", "python -m pytest", "not installed", "tool-missing")], false, false, None, &["python: python -m pytest: not installed", "tool fault: tool-missing; slower path: python installed, then the same command"]),
            ("met after stop", &[(1, "python", "python -m pytest", "not installed", "tool-missing")], false, false, None, &["python: python -m pytest: not installed", "tool fault: tool-missing; slower path: python installed, then the same command"]),
            ("faulted source", &[], true, false, Some("4:<stop text>\nnamed py:a"), &[]),
            ("met and faulted", &[(-1, "python", "python -m pytest", "not installed", "tool-missing")], true, false, Some("4:<stop text>\nnamed py:a\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"), &[]),
            ("failed source filtering", &[(-1, "python", "python -m pytest", "not installed", "tool-missing")], true, true, Some("4:<stop text>\nnamed py:c\nnamed py:a\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"), &[]),
            ("two met before stop", &[(-2, "first", "first list", "failed", "tool-failed"), (-1, "second", "second list", "failed", "tool-failed")], false, false, Some("4:<stop text>\nsecond: second list: failed\ntool fault: tool-failed; slower path: second list run by hand until it answers, then the same command\nfirst: first list: failed\ntool fault: tool-failed; slower path: first list run by hand until it answers, then the same command"), &[]),
            ("early and late", &[(-1, "first", "first list", "failed", "tool-failed"), (1, "second", "second list", "failed", "tool-failed")], false, false, Some("4:<stop text>\nsecond: second list: failed\ntool fault: tool-failed; slower path: second list run by hand until it answers, then the same command\nfirst: first list: failed\ntool fault: tool-failed; slower path: first list run by hand until it answers, then the same command"), &[]),
        ] {
            let result = std::panic::catch_unwind(|| {
                let t = Instant::now() + Duration::from_secs(60);
                let mut refused = Refused {
                    stopped: Some(("py:b".into(), "<stop text>".into(), kind)),
                    stopped_at: Some(t),
                    ..Default::default()
                };
                for &(offset, tool, command, cause, reason) in met_faults {
                    let distance = Duration::from_secs(offset.unsigned_abs());
                    let met = if offset < 0 { t - distance } else { t + distance };
                    refused.met_faults.push(MetFault::new(tool, command, cause, reason, met));
                }
                if faulted {
                    refused.faulted.push(("py:a".into(), "x\ntool fault: tool-missing; slower path: p".into()));
                }
                if failed {
                    refused.failed = vec!["py:a".into(), "py:b".into(), "py:c".into()];
                }
                let stop = RunFault::Stopped(kind, "<stop text>".into());
                let mut said = Vec::new();
                let actual = super::stop_outranked::stop_outranked(&refused, stop.clone(), &|s| format!("named {s}"), &mut said);
                let expected = expected.map_or(stop, |text| RunFault::Failed(text.into()));
                assert_eq!((actual, said), (expected, expected_said.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()), "{case}, {kind:?}");
            });
            if result.is_err() { failures.push((case, kind)); }
        }
    }
    for (case, roots, expected) in [
        ("only a faulted", &[("py:a", "shared fault")][..], "4:<stop text>\nnamed py:a"),
        ("both faulted", &[("py:a", "shared fault"), ("py:c", "shared fault")][..], "4:<stop text>\nnamed py:c\nnamed py:a"),
    ] {
        let checked = std::panic::catch_unwind(|| {
            let refused = Refused {
                visited: vec!["py:a".into(), "py:c".into()],
                faulted: roots.iter().map(|(root, fault)| ((*root).into(), (*fault).into())).collect(),
                ..Default::default()
            };
            let mut said = Vec::new();
            let actual = super::stop_outranked::stop_outranked(
                &refused, RunFault::Stopped(StopKind::Ended, "<stop text>".into()),
                &|root| format!("named {root}"), &mut said,
            );
            assert_eq!(actual, RunFault::Failed(expected.into()), "{case}");
            assert!(said.is_empty(), "{case}: {said:?}");
        });
        if checked.is_err() { failures.push((case, StopKind::Ended)); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

#[test]
fn a_fault_before_an_unnamed_stop_starts_on_the_first_line() {
    let met = Instant::now();
    let refused = Refused {
        stopped: Some(("py:b".into(), String::new(), StopKind::Ended)),
        stopped_at: Some(met + Duration::from_secs(1)),
        met_faults: vec![MetFault::new("python", "python -m pytest", "not installed", "tool-missing", met)],
        ..Default::default()
    };
    let stop = RunFault::Stopped(StopKind::Ended, String::new());
    let mut said = Vec::new();
    let actual = super::stop_outranked::stop_outranked(&refused, stop, &|s| format!("named {s}"), &mut said);
    assert_eq!(actual, RunFault::Failed("4:python: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command".into()));
    assert!(said.is_empty());
}
