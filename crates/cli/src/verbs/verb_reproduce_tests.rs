use super::verb_reproduce;
use crate::args::{ProvenArgs, ReproduceArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::{CheckReport, PastNumber, ReproduceReport, Verdict};
use crate::seam::{Proving, RunOutcome, SeamError, Shown};
use receipts::{Number, Repeated, Verdict as R};
use std::path::Path;

/// A seam whose reproduce answers with a fixed report or error; the other verbs are not asked here.
struct Fake(Result<ReproduceReport, SeamError>);

impl Proving for Fake {
    fn checks(&self, _: &Path) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn status(&self, _: &Path, _: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn proven(&self, _: &Path, _: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn show(&self, _: &Path, _: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        unreachable!()
    }
    fn run(&self, _: &Path, _: &RunArgs) -> Result<RunOutcome, SeamError> {
        unreachable!()
    }
    fn reproduce(&self, _: &Path, _: &ReproduceArgs) -> Result<ReproduceReport, SeamError> {
        self.0.clone()
    }
}

fn number(value: f64) -> Number {
    Number { name: "speed".to_string(), value, unit: "ops".to_string() }
}

fn report(agreed: bool, past: Vec<PastNumber>) -> ReproduceReport {
    ReproduceReport {
        check: CheckReport {
            id: "speed".to_string(),
            kind: "measure".to_string(),
            verdict: Verdict::Receipt(R::Proven),
            ..CheckReport::default()
        },
        repeats: Repeated::Receipt("aaaabbbbccccdddd".to_string()),
        tolerance: 0.1,
        agreed,
        past,
        cannot: None,
        first_verdict: None,
    }
}

#[test]
fn verb_reproduce_answers_with_the_exit_and_next_step_of_the_seams_answer() {
    let past = vec![PastNumber { first: number(100.0), second: Some(number(50.0)) }];
    let no_receipt =
        SeamError::CannotReproduce { what: "no receipt abc here".to_string(), fix: "ccjin show abc".to_string() };
    let rows = [
        (
            "agreed",
            Fake(Ok(report(true, Vec::new()))),
            false,
            0,
            "reproduced receipt aaaabbbbccccdddd within 10%\n\
             next: it reproduced: save the receipt file under validation/jin/ with your work\n",
        ),
        (
            "past the tolerance",
            Fake(Ok(report(false, past))),
            false,
            1,
            "  past the tolerance: speed 100 ops then 50 ops\ndid not reproduce receipt aaaabbbbccccdddd within 10%\n\
             next: it did not reproduce: see the numbers above\n",
        ),
        ("agreed, as JSON", Fake(Ok(report(true, Vec::new()))), true, 0, ",\"exit\":0,\"next\":\"it reproduced: "),
        ("no receipt to repeat", Fake(Err(no_receipt)), false, 2, "ccjin: no receipt abc here\nnext: ccjin show abc\n"),
    ];
    for (name, world, json, code, says) in rows {
        let args = ReproduceArgs { receipt: Some("aaaabbbbccccdddd".to_string()), json, ..ReproduceArgs::default() };
        let a = verb_reproduce(&args, &world, Path::new("/r"));
        assert_eq!(a.code, code, "row: {name}");
        assert!(a.stdout.contains(says), "row: {name}: stdout lacks {says:?}:\n{}", a.stdout);
        assert_eq!(a.savings, None, "row: {name}");
    }

    let rows = [
        (
            "receipt commit missing, HEAD has jin.toml",
            SeamError::NoCheckFileAtReceipt("c0ffee".into()),
            None,
            "next: ccjin reproduce aaaabbbbccccdddd --at HEAD",
        ),
        (
            "receipt commit and HEAD missing jin.toml",
            SeamError::NoCheckFileAt("c0ffee".into()),
            None,
            "next: add a jin.toml, then: ccjin run",
        ),
        (
            "explicit HEAD missing jin.toml",
            SeamError::NoCheckFileAt("c0ffee".into()),
            Some("HEAD"),
            "next: add a jin.toml, then: ccjin run",
        ),
    ];
    let mut failures = Vec::new();
    for (name, error, at, next) in rows {
        let result = std::panic::catch_unwind(|| {
            let args = ReproduceArgs {
                receipt: Some("aaaabbbbccccdddd".into()),
                at: at.map(str::to_string),
                ..ReproduceArgs::default()
            };
            let answer = verb_reproduce(&args, &Fake(Err(error)), Path::new("/r"));
            assert_eq!(answer.code, 6, "row: {name}");
            assert_eq!(answer.stdout.lines().last(), Some(next), "row: {name}: {}", answer.stdout);
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "no-check-file rows failed: {failures:?}");
}

#[test]
fn verb_reproduce_answers_carry_their_moot_events() {
    use crate::moot::MootEvent;
    use crate::report::FailingTest;

    let mut flaky = report(true, Vec::new());
    flaky.check.verdict = Verdict::Receipt(R::Flaky);
    flaky.check.flaky = vec![FailingTest { name: "t_one".into(), place: "src/a.rs:3".into(), message: "boom".into() }];
    let flaky_event = MootEvent { check: "speed".into(), level: None, what: "flaky: t_one at src/a.rs:3".into() };
    let no_receipt = SeamError::CannotReproduce { what: "no receipt abc here".into(), fix: "ccjin show abc".into() };
    let rows = [
        ("a proven reproduce met none", Fake(Ok(report(true, Vec::new()))), Some(vec![])),
        ("a flaky rerun", Fake(Ok(flaky)), Some(vec![flaky_event])),
        ("a seam error that is not exit 2", Fake(Err(SeamError::Broke("x".into()))), Some(vec![])),
        ("a seam error of exit 2", Fake(Err(no_receipt)), None),
    ];
    for (name, world, moot) in rows {
        let args = ReproduceArgs { receipt: Some("aaaabbbbccccdddd".to_string()), ..ReproduceArgs::default() };
        assert_eq!(verb_reproduce(&args, &world, Path::new("/r")).moot, moot, "row: {name}");
    }
}
