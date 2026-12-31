use super::met_fault_ending::met_fault_ending;
use cjin_discovery::Refused;
use cjin_runner::{MetFault, RunFault};
use std::time::{Duration, Instant};

#[test]
fn met_fault_ending_names_the_earliest_fault_last() {
    let t = Instant::now();
    let later = t + Duration::from_secs(1);
    let a = |met| MetFault::new("python", "python --collect-only a", "not installed", "tool-missing", met);
    let b = |met| MetFault::new("python", "python --collect-only b", "not installed", "tool-missing", met);
    let missing_a = "py:a: python: python --collect-only a: not installed";
    let missing_b = "py:b: python: python --collect-only b: not installed";
    let incomplete = "py:a: python: python --collect-only a: the listing named 0 tests, and pytest counted 1";
    let short = |met| MetFault {
        fault: cjin_cases::ToolFault::listing_incomplete(),
        cause: "python: python --collect-only a: the listing named 0 tests, and pytest counted 1".into(),
        met,
    };
    let at_init = "tool fault: listing-incomplete; slower path: The same command once the runner lists its tests whole, or the declarations written by hand";
    let mixed = vec!["py:t".into(), "py:b".into()];
    let faulted_t = vec![("py:t".into(), "no temp\ntool fault: no-temp-folder; slower path: x".into())];
    let mut failures = Vec::new();
    for (case, failed, whole, met_faults, faulted, temp_met, expected, extra) in [
        ("no met fault", vec!["py:a".into()], vec![], vec![], vec![], None, None),
        ("untimed faulted root alone", vec!["py:t".into()], vec![], vec![], vec![("py:t".into(), "x\ntool fault: tool-missing; slower path: p".into())], None, Some("4:named py:t")),
        ("no failed root", vec![], vec![], vec![a(t)], vec![], None, Some("4:python: python --collect-only a: not installed\ntool fault: tool-missing; slower path: python installed, then the same command")),
        (
            "cause not in listing", vec!["py:a".into()], vec![incomplete.into()], vec![a(t)], vec![], None,
            Some("4:named py:a\npython: python --collect-only a: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "short count ends init with its init slower path", vec!["py:a".into()], vec![incomplete.into()], vec![short(t)], vec![], None,
            Some(&*format!("4:named py:a\n{at_init}")),
        ),
        (
            "short count listed before an earlier fault keeps its init slower path",
            vec!["py:a".into(), "py:b".into()], vec![incomplete.into(), missing_b.into()], vec![short(later), b(t)], vec![], None,
            Some(&*format!("4:named py:a\n{at_init}\nnamed py:b\ntool fault: tool-missing; slower path: python installed, then the same command")),
        ),
        (
            "short count before tool missing ends with tool missing",
            vec!["py:a".into(), "py:b".into()], vec![incomplete.into(), missing_b.into()], vec![short(t), b(later)], vec![], None,
            Some(&*format!("4:named py:a\n{at_init}\nnamed py:b\ntool fault: tool-missing; slower path: python installed, then the same command")),
        ),
        (
            "short count before no temp ends with no temp",
            vec!["py:t".into(), "py:a".into()], vec![incomplete.into()], vec![short(t)], faulted_t.clone(), Some(later),
            Some(&*format!("4:named py:a\n{at_init}\nnamed py:t")),
        ),
        (
            "untimed faulted root and met fault", vec!["py:t".into()], vec![], vec![a(t)],
            vec![("py:t".into(), "x\ntool fault: tool-missing; slower path: p".into())], None,
            Some("4:named py:t\npython: python --collect-only a: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "tool missing before no temp", mixed.clone(), vec![missing_b.into()], vec![b(t)], faulted_t.clone(), Some(later),
            Some("4:named py:t\nnamed py:b\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "no temp before tool missing", mixed.clone(), vec![missing_b.into()], vec![b(later)], faulted_t.clone(), Some(t),
            Some("4:named py:b\ntool fault: tool-missing; slower path: python installed, then the same command\nnamed py:t"),
        ),
        (
            "temp wins a tie", mixed, vec![missing_b.into()], vec![b(t)], faulted_t, Some(t),
            Some("4:named py:b\ntool fault: tool-missing; slower path: python installed, then the same command\nnamed py:t"),
        ),
        (
            "a root met after an unassociated fault",
            vec!["py:e".into(), "py:r".into()],
            vec!["py:e: python: python --collect-only e: not installed".into(), "py:r: pytest: pytest --collect-only r: timed out".into()],
            vec![
                MetFault::new("pytest", "pytest --collect-only r", "timed out", "tool-failed", t + Duration::from_secs(2)),
                MetFault::new("cargo", "cargo test --list", "interrupted", "tool-failed", later),
                MetFault::new("python", "python --collect-only e", "not installed", "tool-missing", t),
            ],
            vec![], None,
            Some("4:cargo: cargo test --list: interrupted\ntool fault: tool-failed; slower path: cargo test --list run by hand until it answers, then the same command\nnamed py:r\ntool fault: tool-failed; slower path: pytest --collect-only r run by hand until it answers, then the same command\nnamed py:e\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "untimed failed root follows timed others before ending root",
            vec!["py:a".into(), "py:untimed".into(), "py:b".into()],
            vec![missing_a.into(), "py:b: pytest: pytest --collect-only b: timed out".into()],
            vec![MetFault::new("pytest", "pytest --collect-only b", "timed out", "tool-failed", later), a(t)],
            vec![], None,
            Some("4:named py:b\ntool fault: tool-failed; slower path: pytest --collect-only b run by hand until it answers, then the same command\nnamed py:untimed\nnamed py:a\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "distinct faults in moment order with an unassociated cause and a duplicate",
            vec!["py:a".into(), "py:b".into()],
            vec![missing_a.into(), "py:b: pytest: pytest --collect-only d: timed out".into()],
            vec![
                MetFault::new("pytest", "pytest --collect-only d", "timed out", "tool-failed", later),
                a(t),
                MetFault::new("cargo", "cargo test --list", "interrupted", "tool-failed", later),
                a(t + Duration::from_secs(2)),
            ],
            vec![], None,
            Some("4:named py:b\ntool fault: tool-failed; slower path: pytest --collect-only d run by hand until it answers, then the same command\ncargo: cargo test --list: interrupted\ntool fault: tool-failed; slower path: cargo test --list run by hand until it answers, then the same command\nnamed py:a\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
    ].into_iter().map(|(case, failed, whole, met_faults, faulted, temp_met, expected)| {
        (case, failed, whole, met_faults, faulted, temp_met, expected, Refused::default())
    }).chain(std::iter::once((
        "tracer findings on whole and unkept roots",
        vec![], vec!["py:a: <listing message>".into()], vec![], vec![], None, None,
        Refused {
            tracer_faulted: vec!["py:a".into()],
            unkept: vec![("py:u".into(), "py:u: file changed".into(), vec![])],
            findings: vec![
                "py:a: the tracer could not see python; it ran untraced".into(),
                "py:u: the tracer could not see python; it ran untraced".into(),
            ],
            ..Default::default()
        },
    ))) {
        let result = std::panic::catch_unwind(|| {
            let refused = Refused { failed, whole, met_faults, faulted, temp_met, ..extra };
            let actual = met_fault_ending(&refused, &|s| format!("named {s}"));
            assert_eq!(actual, expected.map(|text| RunFault::Failed(text.into())), "{case}");
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
