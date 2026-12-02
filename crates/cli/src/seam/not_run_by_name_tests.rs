use super::not_run_by_name::not_run_by_name;
use crate::report::{CheckReport, Verdict};
use receipts::Verdict as R;

/// A row: its name, the run's verdict and reason, the names that did not run, and the verdict and reason expected.
type Row = (&'static str, Verdict, Option<&'static str>, Vec<String>, Verdict, Option<&'static str>);

#[test]
fn not_run_by_name_unproves_a_pass_alone() {
    let unrun = vec!["t_b".to_string(), "t_c".to_string()];
    let said = "--failed could not run t_b, t_c by name: run the whole check: ccjin run demo";
    let rows: Vec<Row> = vec![
        ("a pass with tests not run", Verdict::Receipt(R::Proven), None, unrun.clone(), Verdict::Unproven, Some(said)),
        ("a pass with every test run", Verdict::Receipt(R::Proven), None, Vec::new(), Verdict::Receipt(R::Proven), None),
        ("a missing tool", Verdict::Receipt(R::NotAvailable), Some("cargo"), unrun.clone(), Verdict::Receipt(R::NotAvailable), Some("cargo")),
        ("a broken run", Verdict::Receipt(R::Broken), Some("build failed"), unrun.clone(), Verdict::Receipt(R::Broken), Some("build failed")),
        ("a hung run", Verdict::Receipt(R::Hung), Some("no output"), unrun.clone(), Verdict::Receipt(R::Hung), Some("no output")),
        ("a failing run", Verdict::Receipt(R::Failed), None, unrun, Verdict::Receipt(R::Failed), None),
    ];
    for (name, verdict, reason, unrun, want_verdict, want_reason) in rows {
        let report = CheckReport { id: "demo".into(), verdict, reason: reason.map(str::to_string), ..CheckReport::default() };
        let got = not_run_by_name(report, &unrun, "demo");
        assert_eq!((got.verdict, got.reason.as_deref()), (want_verdict, want_reason), "{name}");
    }
}
