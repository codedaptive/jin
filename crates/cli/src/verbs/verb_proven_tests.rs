use super::verb_proven;
use crate::args::{ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::{CheckReport, Verdict};
use crate::seam::{Proving, RunOutcome, SeamError, Shown};
use std::path::Path;
use receipts::Verdict as R;

/// A seam whose proven answers with fixed checks or an error; the other verbs are not asked here.
struct Fake(Result<Vec<CheckReport>, SeamError>);

impl Proving for Fake {
    fn checks_reply(&self, _: &Path) -> Result<(Vec<CheckReport>, Vec<String>), SeamError> {
        unreachable!()
    }
    fn status(&self, _: &Path, _: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn proven(&self, _: &Path, _: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        self.0.clone()
    }
    fn show(&self, _: &Path, _: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        Ok(None)
    }
    fn run(&self, _: &Path, _: &RunArgs) -> Result<RunOutcome, SeamError> {
        unreachable!()
    }
}

fn head() -> ProvenArgs {
    ProvenArgs { commit: "HEAD".into(), json: true, ..Default::default() }
}

#[test]
fn the_report_names_the_commit_asked_about() {
    let world = Fake(Ok(vec![CheckReport { id: "unit".into(), verdict: Verdict::Receipt(R::Proven), ..Default::default() }]));
    let a = verb_proven(&head(), &world, Path::new("/r"));
    assert_eq!(a.code, 0);
    assert!(a.stdout.starts_with("{\"verb\":\"proven\",\"commit\":\"HEAD\","));
    assert_eq!(a.savings, None);
}

#[test]
fn an_unresolved_commit_is_a_usage_exit() {
    let world = Fake(Err(SeamError::CommitUnresolved("HEAD".into())));
    let a = verb_proven(&head(), &world, Path::new("/r"));
    assert_eq!(a.code, 2);
    assert_eq!(
        a.stdout,
        "{\"verb\":\"proven\",\"error\":\"commit HEAD does not resolve\",\"exit\":2,\
         \"next\":\"name a commit that resolves: git log\"}\n"
    );
}
