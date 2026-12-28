// codechi:test zut
use cjin_discovery::Refused;
use cjin_runner::{MetFault, RunFault, StopKind};
use std::time::{Duration, Instant};

#[test]
fn stop_is_outranked_by_faults_met_before_it() {
    let mut failures = Vec::new();
    for kind in [StopKind::Refused, StopKind::Ended, StopKind::Bound] {
        for (case, met_faults, faulted, failed, expected, expected_said, findings) in [
            ("stop only", &[] as &[(i64, &str, &str, &str, &str)], false, false, None, &[] as &[&str]),
            ("failed root only", &[], false, true, None, &["named py:a", "named py:c"]),
            ("failed root and late", &[(1, "python", "python -m pytest", "not installed", "tool-missing")], false, true, None, &["python: python -m pytest: not installed", "tool fault: tool-missing; slower path: python installed, then the same command", "named py:a", "named py:c"]),
            ("met before stop", &[(-1, "python", "python -m pytest", "not installed", "tool-missing")], false, false, Some("4:<stop text>\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"), &[]),
            ("met at stop", &[(0, "python", "python -m pytest", "not installed", "tool-missing")], false, false, None, &["python: python -m pytest: not installed", "tool fault: tool-missing; slower path: python installed, then the same command"]),
            ("met after stop", &[(1, "python", "python -m pytest", "not installed", "tool-missing")], false, false, None, &["python: python -m pytest: not installed", "tool fault: tool-missing; slower path: python installed, then the same command"]),
            ("faulted source", &[], true, false, None, &["named py:a"]),
            ("met and faulted", &[(-1, "python", "python -m pytest", "not installed", "tool-missing")], true, false, Some("4:<stop text>\nnamed py:a\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"), &[]),
            ("failed source filtering", &[(-1, "python", "python -m pytest", "not installed", "tool-missing")], true, true, Some("4:<stop text>\nnamed py:a\nnamed py:c\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"), &[]),
            ("two met before stop", &[(-2, "first", "first list", "failed", "tool-failed"), (-1, "second", "second list", "failed", "tool-failed")], false, false, Some("4:<stop text>\nsecond: second list: failed\ntool fault: tool-failed; slower path: second list run by hand until it answers, then the same command\nfirst: first list: failed\ntool fault: tool-failed; slower path: first list run by hand until it answers, then the same command"), &[]),
            ("early and late", &[(-1, "first", "first list", "failed", "tool-failed"), (1, "second", "second list", "failed", "tool-failed")], false, false, Some("4:<stop text>\nsecond: second list: failed\ntool fault: tool-failed; slower path: second list run by hand until it answers, then the same command\nfirst: first list: failed\ntool fault: tool-failed; slower path: first list run by hand until it answers, then the same command"), &[]),
            ("added later but met first", &[(-1, "first", "first list", "failed", "tool-failed"), (-2, "second", "second list", "failed", "tool-failed")], false, false, Some("4:<stop text>\nfirst: first list: failed\ntool fault: tool-failed; slower path: first list run by hand until it answers, then the same command\nsecond: second list: failed\ntool fault: tool-failed; slower path: second list run by hand until it answers, then the same command"), &[]),
        ].into_iter().map(|(case, met_faults, faulted, failed, expected, expected_said)| {
            (case, met_faults, faulted, failed, expected, expected_said, Vec::new())
        }).chain(std::iter::once((
            "tracer finding on the stopped root", &[] as &[(i64, &str, &str, &str, &str)], false, false, None, &[] as &[&str],
            vec!["py:b: the tracer could not see python; it ran untraced".into()],
        ))) {
            let result = std::panic::catch_unwind(|| {
                let t = Instant::now() + Duration::from_secs(60);
                let mut refused = Refused {
                    stopped: Some(("py:b".into(), "<stop text>".into(), kind)),
                    stopped_at: Some(t),
                    findings,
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
        ("only a faulted", &[("py:a", "shared fault")][..], &["named py:a"][..]),
        ("both faulted", &[("py:a", "shared fault"), ("py:c", "shared fault")][..], &["named py:a", "named py:c"][..]),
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
            assert_eq!(actual, RunFault::Stopped(StopKind::Ended, "<stop text>".into()), "{case}");
            assert_eq!(said, expected, "{case}");
        });
        if checked.is_err() { failures.push((case, StopKind::Ended)); }
    }
    for (case, temp_offset, met_offset, expected, expected_said) in [
        ("temp met before the met fault", -2_i64, Some(-1_i64), Some("4:<stop text>\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command\nnamed py:a"), &[] as &[&str]),
        ("temp met after the met fault", -1, Some(-2), Some("4:<stop text>\nnamed py:a\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"), &[]),
        ("temp and met fault at the same moment", -1, Some(-1), Some("4:<stop text>\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command\nnamed py:a"), &[]),
        ("temp met at the stop", 0, None, None, &["named py:a"]),
        ("temp met after the stop", 1, None, None, &["named py:a"]),
    ] {
        let checked = std::panic::catch_unwind(|| {
            let t = Instant::now() + Duration::from_secs(60);
            let distance = Duration::from_secs(temp_offset.unsigned_abs());
            let mut refused = Refused {
                stopped: Some(("py:b".into(), "<stop text>".into(), StopKind::Ended)),
                stopped_at: Some(t),
                temp_met: Some(if temp_offset < 0 { t - distance } else { t + distance }),
                faulted: vec![("py:a".into(), "x\ntool fault: no-temp-folder; slower path: p".into())],
                ..Default::default()
            };
            if let Some(offset) = met_offset {
                let distance = Duration::from_secs(offset.unsigned_abs());
                let met = if offset < 0 { t - distance } else { t + distance };
                refused.met_faults.push(MetFault::new("python", "python -m pytest", "not installed", "tool-missing", met));
            }
            let stop = RunFault::Stopped(StopKind::Ended, "<stop text>".into());
            let mut said = Vec::new();
            let actual = super::stop_outranked::stop_outranked(&refused, stop.clone(), &|s| format!("named {s}"), &mut said);
            let expected = expected.map_or(stop, |text| RunFault::Failed(text.into()));
            assert_eq!((actual, said), (expected, expected_said.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()), "{case}");
        });
        if checked.is_err() { failures.push((case, StopKind::Ended)); }
    }
    for (case, met_faults, whole, failed, expected, expected_said) in [
        (
            "short count before tool missing, both before stop",
            &[(-2_i64, "python", "python --collect-only a", "short count", "listing-incomplete"), (-1, "python", "python -m pytest", "not installed", "tool-missing")][..],
            &[][..], &[][..],
            Some("4:<stop text>\npython: python --collect-only a: short count\ntool fault: listing-incomplete; slower path: The same command once the runner lists its tests whole, or the declarations written by hand\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"),
            &[] as &[&str],
        ),
        (
            "short count before stop and tool missing after stop",
            &[(-2, "python", "python --collect-only a", "short count", "listing-incomplete"), (1, "python", "python -m pytest", "not installed", "tool-missing")],
            &[], &[],
            Some("4:<stop text>\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command\npython: python --collect-only a: short count\ntool fault: listing-incomplete; slower path: The same command once the runner lists its tests whole, or the declarations written by hand"),
            &[],
        ),
        (
            "tool missing before stop and short count after stop",
            &[(-1, "python", "python -m pytest", "not installed", "tool-missing"), (1, "python", "python --collect-only a", "short count", "listing-incomplete")],
            &[], &[],
            Some("4:<stop text>\npython: python --collect-only a: short count\ntool fault: listing-incomplete; slower path: The same command once the runner lists its tests whole, or the declarations written by hand\npython: python -m pytest: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"),
            &[],
        ),
        (
            "a failed root met after an early fault",
            &[(-1_i64, "third", "third list", "failed", "tool-failed"), (-3, "first", "first list", "failed", "tool-failed"), (-2, "second", "second list", "failed", "tool-failed")][..],
            &["py:c: third: third list: failed"][..],
            &["py:c"][..],
            Some("4:<stop text>\nsecond: second list: failed\ntool fault: tool-failed; slower path: second list run by hand until it answers, then the same command\nnamed py:c\nthird: third list: failed\ntool fault: tool-failed; slower path: third list run by hand until it answers, then the same command\nfirst: first list: failed\ntool fault: tool-failed; slower path: first list run by hand until it answers, then the same command"),
            &[] as &[&str],
        ),
        (
            "a failed root met after the stop ranks among the late faults",
            &[(-2, "first", "first list", "failed", "tool-failed"), (-1, "second", "second list", "failed", "tool-failed"), (1, "late", "late list", "failed", "tool-failed"), (2, "rootf", "rootf list", "failed", "tool-failed")],
            &["py:c: rootf: rootf list: failed"],
            &["py:c"],
            Some("4:<stop text>\nsecond: second list: failed\ntool fault: tool-failed; slower path: second list run by hand until it answers, then the same command\nlate: late list: failed\ntool fault: tool-failed; slower path: late list run by hand until it answers, then the same command\nnamed py:c\nrootf: rootf list: failed\ntool fault: tool-failed; slower path: rootf list run by hand until it answers, then the same command\nfirst: first list: failed\ntool fault: tool-failed; slower path: first list run by hand until it answers, then the same command"),
            &[],
        ),
        (
            "a failed root met after the stop with nothing early",
            &[(1, "late", "late list", "failed", "tool-failed"), (2, "rootf", "rootf list", "failed", "tool-failed")],
            &["py:c: rootf: rootf list: failed"],
            &["py:c"],
            None,
            &["late: late list: failed", "tool fault: tool-failed; slower path: late list run by hand until it answers, then the same command", "named py:c", "rootf: rootf list: failed", "tool fault: tool-failed; slower path: rootf list run by hand until it answers, then the same command"],
        ),
        (
            "an untimed failed root ranks after a timed one, before the ending",
            &[(-3, "first", "first list", "failed", "tool-failed"), (-1, "third", "third list", "failed", "tool-failed")],
            &["py:c: third: third list: failed"],
            &["py:a", "py:c"],
            Some("4:<stop text>\nnamed py:c\nthird: third list: failed\ntool fault: tool-failed; slower path: third list run by hand until it answers, then the same command\nnamed py:a\nfirst: first list: failed\ntool fault: tool-failed; slower path: first list run by hand until it answers, then the same command"),
            &[],
        ),
    ] {
        let checked = std::panic::catch_unwind(|| {
            let t = Instant::now() + Duration::from_secs(60);
            let refused = Refused {
                stopped: Some(("py:b".into(), "<stop text>".into(), StopKind::Ended)),
                stopped_at: Some(t),
                failed: failed.iter().map(|source| (*source).into()).collect(),
                whole: whole.iter().map(|line| (*line).into()).collect(),
                met_faults: met_faults.iter().map(|&(offset, tool, command, cause, reason)| {
                    let distance = Duration::from_secs(offset.unsigned_abs());
                    let met = if offset < 0 { t - distance } else { t + distance };
                    if reason == "listing-incomplete" {
                        MetFault {
                            fault: cjin_cases::ToolFault::listing_incomplete(),
                            cause: format!("{tool}: {command}: {cause}"),
                            met,
                        }
                    } else {
                        MetFault::new(tool, command, cause, reason, met)
                    }
                }).collect(),
                ..Default::default()
            };
            let stop = RunFault::Stopped(StopKind::Ended, "<stop text>".into());
            let mut said = Vec::new();
            let actual = super::stop_outranked::stop_outranked(&refused, stop.clone(), &|s| format!("named {s}"), &mut said);
            let expected = expected.map_or(stop, |text| RunFault::Failed(text.into()));
            assert_eq!((actual, said), (expected, expected_said.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()), "{case}");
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
