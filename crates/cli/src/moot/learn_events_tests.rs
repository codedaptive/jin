use super::{learn_events, MootEvent};
use crate::report::{CheckReport, Problem, Verdict};
use crate::seam::LearnOutcome;
use procio::{Unseen, UnseenWhy};
use receipts::Verdict as R;

fn outcome(id: &str, level: Option<&str>, verdict: R, reason: Option<&str>) -> LearnOutcome {
    LearnOutcome {
        report: CheckReport {
            id: id.into(),
            level: level.map(Into::into),
            verdict: Verdict::Receipt(verdict),
            reason: reason.map(Into::into),
            ..CheckReport::default()
        },
        left_out: Vec::new(),
        unseen: Vec::new(),
        read_error: None,
        rebuilt: false,
    }
}

fn left_out(what: &str, fix: &str) -> Problem {
    Problem { file: "jin.toml".into(), line: 1, col: 1, what: what.into(), fix: fix.into() }
}

fn event(check: &str, level: Option<&str>, what: &str) -> MootEvent {
    MootEvent { check: check.into(), level: level.map(Into::into), what: what.into() }
}

#[test]
fn learn_events_list_each_outcome_in_order() {
    let unit = LearnOutcome {
        left_out: vec![left_out("reads build.rs, which its cover leaves out", "also = [\"build.rs\"]")],
        unseen: vec![Unseen { program: "/usr/bin/codesign".into(), why: UnseenWhy::ReadLost }],
        ..outcome("unit", Some("fast"), R::Proven, None)
    };
    let lint = LearnOutcome {
        left_out: vec![left_out("reads lint.toml", "also = [\"lint.toml\"]")],
        ..outcome("lint", None, R::Broken, Some("exit 101"))
    };
    let rows: Vec<(&str, Vec<LearnOutcome>, Vec<MootEvent>)> = vec![
        ("no outcomes", vec![], vec![]),
        ("a proven run with nothing left out", vec![outcome("unit", Some("fast"), R::Proven, None)], vec![]),
        (
            "check events, then left out, then not watched, outcome by outcome",
            vec![unit, lint],
            vec![
                event(
                    "unit",
                    Some("fast"),
                    "cover leaves out: reads build.rs, which its cover leaves out; also = [\"build.rs\"]",
                ),
                event(
                    "unit",
                    Some("fast"),
                    "not watched: /usr/bin/codesign (run ccjin learn again; if it repeats, name what the program reads \
                     in also)",
                ),
                event("lint", None, "broken: exit 101"),
                event("lint", None, "cover leaves out: reads lint.toml; also = [\"lint.toml\"]"),
            ],
        ),
    ];
    for (name, outcomes, events) in rows {
        assert_eq!(learn_events(&outcomes), events, "row: {name}");
    }
}
