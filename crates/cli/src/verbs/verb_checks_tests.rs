use super::verb_checks;
use crate::args::{ChecksArgs, ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::{CheckReport, Problem, Verdict};
use crate::seam::{Proving, RunOutcome, SeamError, Shown};
use std::path::Path;
use receipts::Verdict as R;

/// A seam whose checks answers with fixed checks or an error; the other verbs are not asked here.
struct Fake(Result<Vec<CheckReport>, SeamError>);

impl Proving for Fake {
    fn checks(&self, _: &Path) -> Result<Vec<CheckReport>, SeamError> {
        self.0.clone()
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
        unreachable!()
    }
}

#[test]
fn the_checks_are_answered_as_the_checks_verb() {
    let world = Fake(Ok(vec![CheckReport { id: "unit".into(), verdict: Verdict::Receipt(R::Proven), ..Default::default() }]));
    let a = verb_checks(&ChecksArgs { json: true }, &world, Path::new("/r"));
    assert_eq!(a.code, 0);
    assert!(a.stdout.starts_with("{\"verb\":\"checks\","));
    assert_eq!(a.savings, None);
}

#[test]
fn check_file_problems_exit_2_with_the_first_fix_next() {
    let p =
        Problem { file: "tensile.toml".into(), line: 2, col: 3, what: "no command".into(), fix: "add command".into() };
    let a = verb_checks(&ChecksArgs { json: false }, &Fake(Err(SeamError::Problems(vec![p]))), Path::new("/r"));
    assert_eq!(a.code, 2);
    assert_eq!(a.stdout, "tensile.toml:2:3  no command  add command\nnext: add command\n");
}
