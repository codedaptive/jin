use cjin_cases::{RunnerConfig, TestCase, TestKind, ToolFault};
use cjin_procedure::Proved;
use cjin_report::{Ran, Report};
use std::collections::BTreeSet;

macro_rules! bound_after_save_cases {
    ($($name:ident: ($listings:expr, $launched:expr, $outcome:expr, $listed:expr, $refused:expr,
        $scope:expr, $roots:expr, $unknown:expr, $exit:expr, $zero:expr, $prior_refusal:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let runners = vec![
                RunnerConfig {
                    name: "py".into(), kind: "pytest".into(),
                    roots: ["z", "d", "b", "a"].into_iter().map(Into::into).collect(), program: None,
                },
                RunnerConfig {
                    name: "rs".into(), kind: "cargo".into(),
                    roots: ["c", "a"].into_iter().map(Into::into).collect(), program: None,
                },
            ];
            let set = |items: &[&str]| items.iter().map(|item| (*item).to_owned()).collect::<BTreeSet<_>>();
            let scope: Option<Option<Vec<String>>> = $scope;
            let proved = Proved { listings_saved: $listings, launched: $launched, ..Proved::default() };
            let mut report = Report::default();
            if $prior_refusal {
                report.exit = 4;
                report.add_fault(ToolFault::new("listing-incomplete", "retry listing"));
            }
            if let Some(outcome) = $outcome {
                report.ran.push(Ran {
                    case: TestCase {
                        id: "py:a/test_one.py::test_one".into(), runner: "py".into(),
                        kind: TestKind::Pytest { node: "a/test_one.py::test_one".into() },
                    },
                    outcome: outcome.into(), why_error: String::new(), reason: None, seconds: Some(0.0),
                    result_id: "saved-result".into(), output: String::new(), rows: vec![], reads: vec![],
                    compiled: BTreeSet::new(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
                    started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(),
                    evidence: Default::default(), tests_left: vec![], staged_run: None,
                });
            }
            cjin_procedure::bound_after_save(
                &runners, set(&[]), set(&[]), &set($listed), &set($refused),
                scope.as_ref().map(|paths| paths.as_deref()), "", &proved, &mut report,
            );
            let text = report.text();
            assert_eq!(report.exit, $exit, "{text}");
            assert_eq!(report.bound_left.roots, Vec::<String>::from_iter($roots.iter().map(|root: &&str| (*root).into())), "{text}");
            assert_eq!(report.bound_left_unknown, $unknown, "{text}");
            assert_eq!(text.matches("0 test runs started").count(), $zero, "{text}");
            if $prior_refusal {
                assert_eq!(text.lines().last(), Some("tool fault: listing-incomplete; slower path: retry listing"), "{text}");
            }
            if $exit == 4 {
                assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
            } else {
                assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
            }
            if $exit == 0 {
                assert!(!text.contains("the bound passed"), "{text}");
            } else {
                assert!(text.contains("the bound passed"), "{text}");
                if $unknown {
                    assert!(text.contains("how many tests are left is not yet known"), "{text}");
                    assert!(!text.contains("roots not listed:"), "{text}");
                } else {
                    assert!(text.contains(&format!("roots not listed: {}", $roots.join(", "))), "{text}");
                }
            }
        })+
    };
}

bound_after_save_cases! {
    saved_listing_names_unlisted_roots: (1, 0, None::<&str>, &["py:a"], &["py:d"], Some(None),
        &["py:b", "py:z", "rs:a", "rs:c"], false, 5, 1, false),
    nothing_saved_is_no_progress: (0, 0, None::<&str>, &[], &[], Some(None),
        &["py:a", "py:b", "py:d", "py:z", "rs:a", "rs:c"], false, 4, 1, false),
    skipped_result_is_not_saved: (0, 0, Some("skipped"), &[], &[], Some(None),
        &["py:a", "py:b", "py:d", "py:z", "rs:a", "rs:c"], false, 4, 1, false),
    finished_result_counts_with_scoped_roots: (0, 1, Some("pass"), &["py:a"], &[], Some(Some(vec!["a".to_string()])),
        &["rs:a"], false, 5, 0, false),
    saved_unknown_scope_does_not_name_roots: (1, 0, None::<&str>, &[], &[], None,
        &[] as &[&str], true, 5, 1, false),
    saved_with_no_work_left_succeeds: (1, 0, None::<&str>, &["py:a", "py:b", "py:d", "py:z", "rs:a", "rs:c"], &[], Some(None),
        &[] as &[&str], false, 0, 0, false),
    prior_refusal_with_unlisted_root_is_no_progress: (0, 0, None::<&str>, &["py:d", "py:z", "rs:a", "rs:c"], &["py:a"], Some(None),
        &["py:b"], false, 4, 1, true),
}
