use super::{learn_exit::learn_exit, ExitStatus};
use crate::report::{CheckReport, Problem, Verdict};
use crate::seam::LearnOutcome;
use procio::{Unseen, UnseenWhy};
use receipts::Verdict as R;

fn outcome(verdict: R) -> LearnOutcome {
    LearnOutcome { report: CheckReport { verdict: Verdict::Receipt(verdict), ..Default::default() }, left_out: vec![], unseen: vec![], read_error: None, rebuilt: false }
}

#[test]
fn learn_exit_precedence() {
    let mut left = outcome(R::Broken);
    left.left_out.push(Problem::default());
    left.read_error = Some("read".into());
    left.unseen.push(Unseen { program: "/tool".into(), why: UnseenWhy::ReadLost });
    let mut read = outcome(R::Proven);
    read.read_error = Some("read".into());
    let mut unseen = outcome(R::Proven);
    unseen.unseen.push(Unseen { program: "/tool".into(), why: UnseenWhy::ReadLost });
    let rows = [
        ("empty", vec![], ExitStatus::Usage),
        ("left out wins", vec![left], ExitStatus::Usage),
        ("read error", vec![read], ExitStatus::Broke),
        ("hung", vec![outcome(R::Hung)], ExitStatus::Broke),
        ("broken", vec![outcome(R::Broken)], ExitStatus::Broke),
        ("broken beats unseen", vec![unseen.clone(), outcome(R::Broken)], ExitStatus::Broke),
        ("unseen", vec![unseen], ExitStatus::NotAvailable),
        ("missing", vec![outcome(R::NotAvailable)], ExitStatus::NotAvailable),
        ("failed", vec![outcome(R::Failed)], ExitStatus::Proven),
        ("proven", vec![outcome(R::Proven)], ExitStatus::Proven),
    ];
    for (name, outcomes, expected) in rows {
        assert_eq!(learn_exit(&outcomes), expected, "{name}");
    }
}
