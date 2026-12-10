use super::{reproduce_exit, ExitStatus};
use crate::report::{CheckReport, ReproduceReport, Verdict};
use receipts::{Repeated, Verdict as R};

fn report(verdict: R, agreed: bool) -> ReproduceReport {
    ReproduceReport {
        check: CheckReport { id: "speed".to_string(), verdict: Verdict::Receipt(verdict), ..CheckReport::default() },
        repeats: Repeated::Receipt("aaaabbbbccccdddd".to_string()),
        tolerance: 0.1,
        agreed,
        past: Vec::new(),
        cannot: None,
        first_verdict: None,
    }
}

fn with_reason(mut r: ReproduceReport, reason: &str) -> ReproduceReport {
    r.check.reason = Some(reason.to_string());
    r
}

#[test]
fn reproduce_exit_gives_the_first_status_that_applies_and_its_next_step() {
    let cannot = ReproduceReport { cannot: Some("the code differs".to_string()), ..report(R::Broken, true) };
    let missing = ReproduceReport {
        check: CheckReport { missing_tool: Some("hyperfine".to_string()), ..report(R::NotAvailable, false).check },
        ..report(R::NotAvailable, false)
    };
    let store_only = |agreed| {
        let r = report(R::Proven, agreed);
        let check = CheckReport { receipt: Some("1111222233334444".to_string()), receipt_file: None, ..r.check };
        ReproduceReport { check, ..r }
    };
    let rows = [
        (
            "cannot, before a break",
            cannot,
            ExitStatus::Broke,
            "it cannot be reproduced from its commit: the code differs",
        ),
        (
            "broken with a reason",
            with_reason(report(R::Broken, true), "disk full"),
            ExitStatus::Broke,
            "the run broke: disk full; run again",
        ),
        ("hung with no reason", report(R::Hung, true), ExitStatus::Broke, "the run broke; run again"),
        ("a missing tool", missing, ExitStatus::NotAvailable, "install hyperfine"),
        ("no tests", report(R::NoTests, true), ExitStatus::NoTests, "this check ran no test: see its command"),
        (
            "agreed",
            report(R::Proven, true),
            ExitStatus::Proven,
            "it reproduced: save the receipt file under validation/jin/ with your work",
        ),
        ("did not agree", report(R::Proven, false), ExitStatus::Failed, "it did not reproduce: see the numbers above"),
        (
            "agreed, receipt kept in the store only",
            store_only(true),
            ExitStatus::Proven,
            "it reproduced: its receipt is kept in the store: ccjin show 1111222233334444",
        ),
        (
            "did not agree, receipt kept in the store only",
            store_only(false),
            ExitStatus::Failed,
            "it did not reproduce: see the numbers above",
        ),
    ];
    for (name, r, status, next) in rows {
        assert_eq!(reproduce_exit(&r), (status, next.to_string()), "row: {name}");
    }
}
