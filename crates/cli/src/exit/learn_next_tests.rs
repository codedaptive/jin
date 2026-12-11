use super::{learn_next::learn_next, ExitStatus};
use crate::report::{CheckReport, Problem, Verdict};
use crate::seam::LearnOutcome;
use procio::{Unseen, UnseenWhy};
use receipts::Verdict as R;

// (case, outcomes, names asked for, expected status, expected next line)
type Row<'a> = (&'a str, Vec<LearnOutcome>, &'a [String], ExitStatus, &'a str);

fn outcome(verdict: R) -> LearnOutcome {
    LearnOutcome { report: CheckReport { id: "unit".into(), verdict: Verdict::Receipt(verdict), ..Default::default() }, left_out: vec![], unseen: vec![], read_error: None, rebuilt: false }
}

#[test]
fn learn_next_selects_the_first_applicable_action() {
    let mut left = outcome(R::Proven);
    left.left_out.push(Problem { fix: "add \"data\" to also".into(), ..Default::default() });
    let mut read = outcome(R::Broken);
    read.read_error = Some("cannot sort".into());
    let mut broken = outcome(R::Broken);
    broken.report.reason = Some("signal".into());
    let mut unseen = outcome(R::Proven);
    unseen.unseen.push(Unseen { program: "/bin/sh".into(), why: UnseenWhy::Protected });
    let mut rebuilt = outcome(R::Proven);
    rebuilt.unseen.push(Unseen { program: "/usr/bin/cc".into(), why: UnseenWhy::Protected });
    rebuilt.rebuilt = true;
    let mut missing = outcome(R::NotAvailable);
    missing.report.missing_tool = Some("tracer".into());
    let mut spaced = outcome(R::Hung);
    spaced.report.id = "a b".into();
    let typo = vec!["typo".to_string()];
    let rows: [Row; 11] = [
        ("left", vec![left], &typo, ExitStatus::Usage, "add \"data\" to also"),
        ("no match asked", vec![], &typo, ExitStatus::Usage, "no check matches \"typo\": see ccjin checks"),
        ("read", vec![broken.clone(), read], &[], ExitStatus::Broke, "the runner cannot tell its own reads from the run's: cannot sort; fix that, then: ccjin learn unit"),
        ("broken reason", vec![broken], &[], ExitStatus::Broke, "the run broke: signal; run again: ccjin learn unit"),
        ("hung without reason", vec![outcome(R::Hung)], &[], ExitStatus::Broke, "the run broke; run again: ccjin learn unit"),
        ("id quoted", vec![spaced], &[], ExitStatus::Broke, "the run broke; run again: ccjin learn 'a b'"),
        ("unseen", vec![unseen], &[], ExitStatus::NotAvailable, "start the tool by a path outside /usr/bin, /bin, /sbin and /System, or make the learning run on Linux, then: ccjin learn unit"),
        ("unseen rebuilt", vec![rebuilt], &[], ExitStatus::NotAvailable, "make the learning run on Linux, then: ccjin learn unit"),
        ("missing", vec![missing], &[], ExitStatus::NotAvailable, "install tracer"),
        ("proven", vec![outcome(R::Proven)], &[], ExitStatus::Proven, "nothing to add: every selected check's cover holds what its run read"),
        ("other", vec![], &[], ExitStatus::Failed, "ccjin learn"),
    ];
    for (name, outcomes, asked, status, expected) in rows {
        assert_eq!(learn_next(&outcomes, asked, status), expected, "{name}");
    }
}
