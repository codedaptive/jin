use super::verb_run;
use crate::args::{ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::{CheckReport, Verdict};
use crate::savings::RunCount;
use crate::seam::{Proving, RunOutcome, SeamError, Shown};
use std::path::Path;
use receipts::Verdict as R;

/// A seam whose run answers with a fixed outcome or error; the other verbs are not asked here.
struct Fake(Result<RunOutcome, SeamError>);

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
        Ok(None)
    }
    fn run(&self, _: &Path, _: &RunArgs) -> Result<RunOutcome, SeamError> {
        self.0.clone()
    }
}

fn check(id: &str) -> CheckReport {
    CheckReport { id: id.into(), kind: "test".into(), verdict: Verdict::Receipt(R::Proven), answered: true, ..Default::default() }
}

fn answered(id: &str, chars: u64, wall_seconds: f64) -> RunCount {
    RunCount { check: id.into(), chars, wall_seconds: Some(wall_seconds), ran: false, ..Default::default() }
}

fn outcome() -> Fake {
    Fake(Ok(RunOutcome { reports: vec![check("unit")], counts: vec![answered("unit", 40_000, 30.0)], ..Default::default() }))
}

fn json() -> RunArgs {
    RunArgs { json: true, ..Default::default() }
}

#[test]
fn text_run_counts_the_answered_runs_and_carries_the_line() {
    let world = Fake(Ok(RunOutcome {
        reports: vec![CheckReport { receipt: Some("receipt1".into()), ..check("unit") }],
        counts: vec![RunCount { check: "unit".into(), receipt: "receipt1".into(), started_ms: 1000, wall_seconds: Some(30.0), chars: 40_000, ..Default::default() }],
        ..Default::default()
    }));
    let a = verb_run(&RunArgs::default(), &world, Path::new("/r"), Some("s"));
    assert_eq!(a.runs, Some(crate::savings::RunsCall { top: None, checks: vec![crate::savings::RunsCheck { check: "unit".into(), receipt: Some("receipt1".into()), answered: true, verdict: "proven".into(), started_ms: Some(1000), wall_seconds: Some(30.0) }] }));
    assert_eq!(a.code, 0);
    let s = a.savings.unwrap();
    assert_eq!((s.runs, s.runs_answered, s.runs_made), (1, 1, 0));
    assert_eq!(s.baseline_tokens, 10_000);
    assert_eq!(s.seconds_saved, 30);
    let line = a.line.unwrap();
    assert!(line.starts_with("[ccjin] tokens saved ≈ "));
    assert!(line.contains("vs the raw output of 1 run(s) ≈ 10,000 tok (estimate)."));
    assert!(!line.contains('\n'));
    assert!(!a.stdout.contains("[ccjin]"));
    assert!(a.stdout.ends_with("next: nothing to do: every selected check is proven\n"));
}

#[test]
fn text_output_is_counted_in_characters_not_bytes() {
    let world = Fake(Ok(RunOutcome { reports: vec![check("énoncé")], counts: vec![answered("énoncé", 4, 0.0)], ..Default::default() }));
    let a = verb_run(&RunArgs::default(), &world, Path::new("/r"), Some("s"));
    let s = a.savings.unwrap();
    assert_ne!(a.stdout.len(), a.stdout.chars().count());
    assert_eq!(s.output_chars, a.stdout.chars().count() as u64);
}

#[test]
fn json_output_counts_the_object_without_saved_then_prints_saved_last() {
    let a = verb_run(&json(), &outcome(), Path::new("/r"), Some("s"));
    assert_eq!(a.code, 0);
    assert_eq!(a.line, None);
    let s = a.savings.unwrap();
    let at = a.stdout.find(",\"saved\":{").unwrap();
    let without_saved = format!("{}}}\n", &a.stdout[..at]);
    assert_eq!(s.output_chars, without_saved.chars().count() as u64);
    assert!(a.stdout[at..].starts_with(",\"saved\":{\"counted\":[{\"check\":\"unit\",\"chars\":40000,\"ran\":false}]"));
    // Each member bounded by its neighbours' separators, so a longer number or text cannot also match.
    assert!(a.stdout[at..].contains(",\"baseline_tokens\":10000,"));
    assert!(a.stdout[..at].ends_with(",\"exit\":0,\"next\":\"nothing to do: every selected check is proven\""));
    assert!(a.stdout.ends_with("}}\n"));
    assert_eq!(a.stdout.lines().count(), 1);
}

#[test]
fn no_counted_run_has_no_saving() {
    let world = Fake(Ok(RunOutcome { reports: vec![check("unit")], ..Default::default() }));
    for args in [RunArgs::default(), json()] {
        let a = verb_run(&args, &world, Path::new("/r"), Some("s"));
        assert_eq!((a.savings, a.line.as_deref()), (None, None));
        assert!(!a.stdout.contains("saved"));
    }
}

#[test]
fn exit_2_has_no_saving() {
    let world = Fake(Ok(RunOutcome { counts: vec![answered("unit", 400, 1.0)], ..Default::default() }));
    let a = verb_run(&RunArgs::default(), &world, Path::new("/r"), Some("s"));
    assert_eq!(a.code, 2);
    assert_eq!(a.runs, Some(crate::savings::RunsCall { top: None, checks: vec![] }));
    assert_eq!((a.savings, a.line), (None, None));
}

#[test]
fn a_failed_only_run_is_partial() {
    let a = verb_run(&RunArgs { failed: true, ..Default::default() }, &outcome(), Path::new("/r"), None);
    assert_eq!(a.code, 6);
    assert!(a.stdout.ends_with("next: those tests pass; now the whole check: ccjin run unit\n"));
}

#[test]
fn a_seam_error_is_answered_without_saving() {
    let world = Fake(Err(SeamError::NotAvailable { tool: "git".into() }));
    let a = verb_run(&RunArgs::default(), &world, Path::new("/r"), Some("s"));
    assert_eq!(a.code, 3);
    assert_eq!(a.runs, Some(crate::savings::RunsCall { top: None, checks: vec![] }));
    assert_eq!(a.savings, None);
    assert!(a.stdout.starts_with("ccjin: run cannot finish: git is not installed\n"));
}

#[test]
fn no_session_or_an_empty_one_has_no_saving() {
    for (session, args) in [(None, RunArgs::default()), (None, json()), (Some(""), RunArgs::default()), (Some(""), json())] {
        let a = verb_run(&args, &outcome(), Path::new("/r"), session);
        assert_eq!(a.code, 0, "{session:?} json={}", args.json);
        assert_eq!((a.savings, a.line.as_deref()), (None, None), "{session:?} json={}", args.json);
        assert!(!a.stdout.contains("\"saved\""), "{session:?}: {}", a.stdout);
        assert!(a.stdout.contains("unit"), "{session:?}: {}", a.stdout);
    }
}
