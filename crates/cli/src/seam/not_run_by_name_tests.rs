use super::not_run_by_name::not_run_by_name;
use crate::report::{CheckReport, Verdict};
use receipts::Verdict as R;

/// A row: its name, the run's verdict, whether flaky counts, and its reason, the names that did not run, and the
/// verdict and reason expected.
type Row = (&'static str, Verdict, bool, Option<&'static str>, Vec<String>, Verdict, Option<&'static str>);

#[test]
fn not_run_by_name_unproves_a_pass_alone() {
    let unrun = vec!["t_b".to_string(), "t_c".to_string()];
    let said = "--failed could not run t_b, t_c by name: run the whole check: ccjin run demo";
    let rows: Vec<Row> = vec![
        ("a pass with tests not run", Verdict::Receipt(R::Proven), false, None, unrun.clone(), Verdict::Unproven, Some(said)),
        ("a pass with every test run", Verdict::Receipt(R::Proven), false, None, Vec::new(), Verdict::Receipt(R::Proven), None),
        ("a flaky run where flaky counts", Verdict::Receipt(R::Flaky), true, None, unrun.clone(), Verdict::Unproven, Some(said)),
        ("a flaky run where flaky does not count", Verdict::Receipt(R::Flaky), false, None, unrun.clone(), Verdict::Receipt(R::Flaky), None),
        ("a missing tool", Verdict::Receipt(R::NotAvailable), false, Some("cargo"), unrun.clone(), Verdict::Receipt(R::NotAvailable), Some("cargo")),
        ("a broken run", Verdict::Receipt(R::Broken), false, Some("build failed"), unrun.clone(), Verdict::Receipt(R::Broken), Some("build failed")),
        ("a hung run", Verdict::Receipt(R::Hung), false, Some("no output"), unrun.clone(), Verdict::Receipt(R::Hung), Some("no output")),
        ("a failing run", Verdict::Receipt(R::Failed), false, None, unrun, Verdict::Receipt(R::Failed), None),
    ];
    for (name, verdict, flaky_counts, reason, unrun, want_verdict, want_reason) in rows {
        let report = CheckReport {
            id: "demo".into(),
            verdict,
            flaky_counts,
            reason: reason.map(str::to_string),
            ..CheckReport::default()
        };
        let got = not_run_by_name(report, &unrun);
        assert_eq!((got.verdict, got.reason.as_deref()), (want_verdict, want_reason), "{name}");
    }
    // (case, id, ad hoc words, expected reason)
    let steps: &[(&str, &str, &[&str], &str)] = &[
        ("a declared id with a space", "a b", &[],
            "--failed could not run t_b by name: run the whole check: ccjin run 'a b'"),
        ("an ad hoc check", "cargo test", &["cargo", "test"],
            "--failed could not run t_b by name: run the whole check: ccjin run -- cargo test"),
        ("an ad hoc word with a space", "sh -c echo hi", &["sh", "-c", "echo hi"],
            "--failed could not run t_b by name: run the whole check: ccjin run -- sh -c 'echo hi'"),
    ];
    for (name, id, adhoc, want) in steps {
        let pass = CheckReport {
            id: id.to_string(),
            adhoc: adhoc.iter().map(|word| word.to_string()).collect(),
            verdict: Verdict::Receipt(R::Proven),
            ..CheckReport::default()
        };
        assert_eq!(not_run_by_name(pass, &["t_b".to_string()]).reason.as_deref(), Some(*want), "{name}");
    }
}
