use super::check_report_from_check_tests::check;
use super::checks_answer::checks_answer;
use super::SeamError;
use crate::report::{Problem, Verdict};
use checks::Checked;
use receipts::Verdict as R;

fn checks_problem(file: &str, line: usize, what: &str) -> checks::Problem {
    checks::Problem { file: file.into(), line, col: 1, what: what.into(), fix: "fix it".into() }
}

fn problem(file: &str, line: u32, what: &str) -> Problem {
    Problem { file: file.into(), line, col: 1, what: what.into(), fix: "fix it".into() }
}

#[test]
fn problems_are_the_answer_in_their_order() {
    let checked = Checked {
        checks: vec![check("a", &["make"], &[])],
        problems: vec![checks_problem("a/tensile.toml", 3, "first"), checks_problem("tensile.toml", 1, "second")],
    };
    assert_eq!(
        checks_answer(&checked, &|_| true),
        Err(SeamError::Problems(vec![problem("a/tensile.toml", 3, "first"), problem("tensile.toml", 1, "second")]))
    );
}

#[test]
fn each_check_is_reported_in_its_order() {
    let checked = Checked {
        checks: vec![check("zeta", &["make"], &[]), check("alpha", &["cargo"], &[])],
        problems: Vec::new(),
    };
    let reports = checks_answer(&checked, &|p| p == "make").unwrap();
    let got: Vec<(&str, Verdict)> = reports.iter().map(|r| (r.id.as_str(), r.verdict)).collect();
    assert_eq!(got, vec![("zeta", Verdict::Unproven), ("alpha", Verdict::Receipt(R::NotAvailable))]);
}

#[test]
fn no_checks_and_no_problems_is_no_reports() {
    assert_eq!(checks_answer(&Checked::default(), &|_| true), Ok(Vec::new()));
}
