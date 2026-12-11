use super::{check_events, MootEvent};
use crate::report::{CheckReport, FailingTest, Verdict};
use receipts::{Mismatch, Verdict as R};

fn report(verdict: Verdict, answered: bool) -> CheckReport {
    CheckReport { id: "unit".into(), level: Some("fast".into()), verdict, answered, ..CheckReport::default() }
}

fn test(name: &str, place: &str) -> FailingTest {
    FailingTest { name: name.into(), place: place.into(), message: "boom".into() }
}

fn because(verdict: R, reason: Option<&str>, missing_tool: Option<&str>) -> CheckReport {
    CheckReport {
        reason: reason.map(Into::into),
        missing_tool: missing_tool.map(Into::into),
        ..report(Verdict::Receipt(verdict), false)
    }
}

#[test]
fn check_events_name_what_a_team_learns_from() {
    let tool = Mismatch::Tool { name: "cargo".into(), recorded: "1.80".into(), current: Some("1.81".into()) };
    let platform = Mismatch::Platform { recorded: "linux-x64".into(), current: "macos-arm64".into() };
    let rows: Vec<(&str, CheckReport, Vec<&str>)> = vec![
        ("answered proven", report(Verdict::Receipt(R::Proven), true), vec![]),
        ("answered flaky", report(Verdict::Receipt(R::Flaky), true), vec![]),
        ("ran proven", report(Verdict::Receipt(R::Proven), false), vec![]),
        ("ran failed", report(Verdict::Receipt(R::Failed), false), vec![]),
        ("ran no tests", report(Verdict::Receipt(R::NoTests), false), vec![]),
        (
            "flaky names each test and place",
            CheckReport {
                flaky: vec![test("t_one", "src/a.rs:3"), test("t_two", "src/b.rs:9")],
                ..report(Verdict::Receipt(R::Flaky), false)
            },
            vec!["flaky: t_one at src/a.rs:3; t_two at src/b.rs:9"],
        ),
        (
            "a secret-looking flaky name is its hash",
            CheckReport {
                flaky: vec![test("auth_ghp_16C7e42F292c6912E7710c838347Ae178B4a", "src/a.rs:3")],
                ..report(Verdict::Receipt(R::Flaky), false)
            },
            vec!["flaky: secret-86201b491c19632f at src/a.rs:3"],
        ),
        ("broken with its reason", because(R::Broken, Some("disk full"), None), vec!["broken: disk full"]),
        ("broken with no reason", because(R::Broken, None, None), vec!["broken"]),
        ("hung with its reason", because(R::Hung, Some("no output in 600 s"), None), vec!["hung: no output in 600 s"]),
        ("hung with no reason", because(R::Hung, None, None), vec!["hung"]),
        ("not available: the tool first", because(R::NotAvailable, Some("x"), Some("cargo")), vec![
            "not available: cargo",
        ]),
        ("not available: else the reason", because(R::NotAvailable, Some("no python"), None), vec![
            "not available: no python",
        ]),
        ("not available: neither", because(R::NotAvailable, None, None), vec!["not available"]),
        (
            "disputed, answered, files nothing",
            CheckReport { disputed: vec!["t_a".into(), "t_b".into()], ..report(Verdict::Disputed, true) },
            vec![],
        ),
        (
            "disputed, not answered, names its tests",
            CheckReport { disputed: vec!["t_a".into(), "t_b".into()], ..report(Verdict::Disputed, false) },
            vec!["disputed: t_a, t_b"],
        ),
        ("disputed with no tests", report(Verdict::Disputed, false), vec!["disputed"]),
        (
            "a rerun for a tool version",
            CheckReport { rerun: Some(tool), ..report(Verdict::Receipt(R::Proven), false) },
            vec!["run again: records cargo 1.80, this machine has 1.81"],
        ),
        (
            "a verdict and a rerun for the platform",
            CheckReport { rerun: Some(platform), ..because(R::Broken, Some("oom"), None) },
            vec!["broken: oom", "run again: was made on linux-x64, this machine is macos-arm64"],
        ),
    ];
    for (name, report, whats) in rows {
        let expected: Vec<MootEvent> = whats
            .into_iter()
            .map(|what| MootEvent { check: "unit".into(), level: Some("fast".into()), what: what.into() })
            .collect();
        assert_eq!(check_events(&report), expected, "row: {name}");
    }
}

#[test]
fn check_events_carry_no_level_when_the_check_has_none() {
    let report = CheckReport { level: None, ..because(R::Hung, None, None) };
    assert_eq!(check_events(&report), [MootEvent { check: "unit".into(), level: None, what: "hung".into() }]);
}
