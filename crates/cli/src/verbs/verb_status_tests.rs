use super::verb_status;
use crate::args::{ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::{CheckReport, Verdict};
use crate::seam::{Proving, RunOutcome, SeamError, Shown};
use std::path::Path;

/// A seam whose status answers with fixed checks or an error; the other verbs are not asked here.
struct Fake(Result<Vec<CheckReport>, SeamError>);

impl Proving for Fake {
    fn checks(&self, _: &Path) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn status(&self, _: &Path, _: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        self.0.clone()
    }
    fn proven(&self, _: &Path, _: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn show(&self, _: &Path, _: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        Ok(None)
    }
    fn run(&self, _: &Path, _: &RunArgs) -> Result<RunOutcome, SeamError> {
        unreachable!()
    }
}

#[test]
fn unproven_status_exits_6_as_status_and_has_no_saving() {
    let world = Fake(Ok(vec![CheckReport { id: "unit".into(), verdict: Verdict::Unproven, ..Default::default() }]));
    let a = verb_status(&StatusArgs { json: true, ..Default::default() }, &world, Path::new("/r"));
    assert_eq!(a.code, 6);
    assert!(a.stdout.starts_with("{\"verb\":\"status\",\"commit\":null,"));
    assert_eq!((a.savings, a.line), (None, None));
}

#[test]
fn status_without_a_matching_check_names_the_selector() {
    let rows = [("unmatched selector", vec!["typo".into()], 2, "next: no check matches \"typo\": see ccjin checks")];
    for (name, selectors, code, next) in rows {
        let answer = verb_status(&StatusArgs { selectors, ..Default::default() }, &Fake(Ok(vec![])), Path::new("/r"));
        assert_eq!(answer.code, code, "row: {name}");
        assert_eq!(answer.stdout.lines().last(), Some(next), "row: {name}: {}", answer.stdout);
    }
}

#[test]
fn a_seam_error_names_the_status_verb() {
    let world = Fake(Err(SeamError::NotAvailable { tool: "git".into() }));
    let a = verb_status(&StatusArgs::default(), &world, Path::new("/r"));
    assert_eq!(a.code, 3);
    assert!(a.stdout.starts_with("ccjin: status cannot finish: git is not installed\n"));
}
