use super::learn_report::learn_report;
use crate::report::{CheckReport, Problem};
use crate::seam::LearnOutcome;
use procio::{Unseen, UnseenWhy};

#[test]
fn learn_report_gathers_problems_and_extends_notes_in_order() {
    let first = LearnOutcome {
        report: CheckReport { id: "one".into(), notes: vec!["already there".into()], ..Default::default() },
        left_out: vec![Problem { what: "first".into(), ..Default::default() }],
        unseen: vec![Unseen { program: "/bin/sh".into(), why: UnseenWhy::Protected }],
        read_error: Some("cannot sort".into()),
        rebuilt: false,
    };
    let second = LearnOutcome {
        report: CheckReport { id: "two".into(), ..Default::default() },
        left_out: vec![Problem { what: "second".into(), ..Default::default() }],
        unseen: vec![Unseen { program: "/tool".into(), why: UnseenWhy::ReadLost }], read_error: None,
        rebuilt: false,
    };
    let third = LearnOutcome {
        report: CheckReport { id: "three".into(), ..Default::default() },
        left_out: vec![],
        unseen: vec![Unseen { program: "/usr/bin/cc".into(), why: UnseenWhy::Protected }], read_error: None,
        rebuilt: true,
    };
    let report = learn_report(&[first, second, third]);
    assert_eq!(report.verb, "learn", "verb");
    assert_eq!(report.problems.iter().map(|p| p.what.as_str()).collect::<Vec<_>>(), vec!["first", "second"], "problem order");
    assert_eq!(report.checks.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), vec!["one", "two", "three"], "check order");
    assert_eq!(report.checks[0].notes, vec!["already there", "/bin/sh was not watched, so what it read was not seen: start the tool by a path outside /usr/bin, /bin, /sbin and /System, or make the learning run on Linux", "its reads cannot be sorted, so it gets no also line: cannot sort"], "first notes");
    assert_eq!(report.checks[1].notes, vec!["/tool was not watched, so what it read was not seen: run ccjin learn again; if it repeats, name what the program reads in also"], "second notes");
    assert_eq!(report.checks[2].notes, vec!["/usr/bin/cc was not watched, so what it read was not seen: make the learning run on Linux"], "rebuilt notes");
}
