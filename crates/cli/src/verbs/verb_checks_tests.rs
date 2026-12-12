use super::verb_checks;
use crate::args::{ChecksArgs, ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::{CheckReport, Problem, Verdict};
use crate::seam::{Proving, RunOutcome, SeamError, Shown};
use std::path::Path;
use receipts::Verdict as R;

struct Fake(Result<Vec<CheckReport>, SeamError>);

impl Proving for Fake {
    fn checks_reply(&self, _: &Path) -> Result<(Vec<CheckReport>, Vec<String>), SeamError> {
        Ok((self.0.clone()?, vec!["jin.toml: merge=union".into()]))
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
fn a_reply_note_needs_no_check_and_keeps_the_exit_of_no_checks() {
    let a = verb_checks(&ChecksArgs { json: false }, &Fake(Ok(vec![])), Path::new("/r"));
    assert_eq!(a.code, 2);
    assert!(a.stdout.starts_with("note: jin.toml: merge=union\nnext: "));
}

#[test]
fn check_file_problems_exit_2_with_the_first_fix_next() {
    let p =
        Problem { file: "jin.toml".into(), line: 2, col: 3, what: "no command".into(), fix: "add command".into() };
    let a = verb_checks(&ChecksArgs { json: false }, &Fake(Err(SeamError::Problems(vec![p]))), Path::new("/r"));
    assert_eq!(a.code, 2);
    assert_eq!(a.stdout, "jin.toml:2:3  no command  add command\nnext: add command\n");
}
