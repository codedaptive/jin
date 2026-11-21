use super::verb_status;
use crate::args::{ProvenArgs, RunArgs, StatusArgs};
use crate::report::{CheckReport, Verdict};
use crate::seam::{Proving, RunOutcome, SeamError};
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
fn a_seam_error_names_the_status_verb() {
    let world = Fake(Err(SeamError::NotBuilt { lane: "receipts", api: "look up receipts" }));
    let a = verb_status(&StatusArgs::default(), &world, Path::new("/r"));
    assert_eq!(a.code, 3);
    assert!(a
        .stdout
        .starts_with("tn: status cannot finish: this build of tn has no receipts API to look up receipts\n"));
}
