// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, ZoneConfig};
use cjin_procedure::Ask;
use cjin_report::{BoundLeft, Report};
use cjin_runner::{RunFault, StopKind};
use stand_ins::Repo;
use std::time::Duration;

macro_rules! discovery_bound_cases {
    ($($name:ident: ($zone:expr, $left:expr, [$($root:expr),* $(,)?])),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let present = vec![
                RunnerConfig {
                    name: "py".into(), kind: "pytest".into(),
                    roots: ["a", "b", "top"].into_iter().map(Into::into).collect(), program: None,
                },
                RunnerConfig {
                    name: "rs".into(), kind: "cargo".into(),
                    roots: vec!["a".into()], program: None,
                },
            ];
            let zones = ["a", "b"].into_iter().map(|name| ZoneConfig {
                name: name.into(), paths: vec![name.into()], shared: false,
            }).collect::<Vec<_>>();
            let ask = Ask { zone: $zone.map(String::from), ..Ask::default() };
            let reason = cjin_runner::stopped_text("cargo metadata", Duration::ZERO, true, "");
            let mut report = Report::default();
            cjin_procedure::bound_before_work(&present, &zones, &ask, &reason, &mut report);

            assert_eq!(report.shown_findings().next(), Some(&format!("the bound passed before the first test could be launched; {}. {reason}", $left)));
            assert!(report.shown_findings().any(|line| line == "0 test runs started, and neither a finished test nor the whole listing of a root was saved."), "{}", report.text());
            assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
            assert_eq!(report.exit, 4, "{}", report.text());
            assert_eq!(report.text().matches("0 test runs started").count(), 1, "{}", report.text());
            assert_eq!(report.bound_left, BoundLeft { roots: vec![$($root.into()),*], tests: vec![] }, "{}", report.text());
        })+
    };
}

discovery_bound_cases! {
    named_zone_roots: (Some("a"), "roots not listed: py:a, rs:a", ["py:a", "rs:a"]),
    unnamed_zone_unknown: (None::<&str>, "how many tests are left is not yet known", []),
}

#[test]
fn scope_open_bound_before_change_says_not_yet_known() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.git_fails.insert("file_states", RunFault::Stopped(
        StopKind::Bound, cjin_runner::stopped_text("git ls-files", Duration::ZERO, true, ""),
    ));
    let (report, result) = repo.prove("zut", None, false, false);
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(report.exit, 4, "{text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
    assert!(report.shown_findings().any(|line| line.contains("how many tests are left is not yet known")), "{text}");
    assert!(!text.contains("roots not listed"), "{text}");
    assert_eq!(text.matches("0 test runs started").count(), 1, "{text}");
}
