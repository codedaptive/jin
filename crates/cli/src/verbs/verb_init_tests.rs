use super::verb_init;
use crate::args::{InitArgs, ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::CheckReport;
use crate::seam::{CheckFileOutcome, InitOutcome, Proving, RunOutcome, SeamError, Shown};
use std::cell::Cell;
use std::path::Path;

/// A seam whose init answers with a fixed outcome or error and keeps the `no_learn` init_with was given; the other
/// verbs are not asked here.
struct Fake(Result<InitOutcome, SeamError>, Cell<Option<bool>>);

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
    fn init(&self, _: &Path) -> Result<InitOutcome, SeamError> {
        self.0.clone()
    }
    fn init_with(&self, folder: &Path, args: &InitArgs) -> Result<InitOutcome, SeamError> {
        self.1.set(Some(args.no_learn));
        self.init(folder)
    }
}

#[test]
fn verb_init_answers_the_outcome_or_the_seam_error() {
    let check_file = CheckFileOutcome::Kept { tracked: true };
    let kept = InitOutcome { check_file, made_folder: true, added_line: false };
    let rows = [
        (
            false,
            false,
            Ok(kept.clone()),
            0,
            "jin.toml is there already: not changed\n\
             made validation/jin/\n\
             .gitattributes has validation/jin/** -diff already\n\
             next: git add validation/jin, then: ccjin checks\n",
        ),
        (
            true,
            true,
            Ok(kept),
            0,
            "{\"verb\":\"init\",\"check_file\":\"kept\",\"shapes\":[],\"checks\":[],\"why\":null,\
             \"folder\":\"made\",\"gitattributes\":\"there\",\"changed\":true,\"exit\":0,\
             \"next\":\"git add validation/jin, then: ccjin checks\"}\n",
        ),
        (
            false,
            true,
            Err(SeamError::NoProposal("Cargo.toml:1:1  cannot read  fix it".into())),
            2,
            "ccjin: no jin.toml proposed: Cargo.toml:1:1  cannot read  fix it\nnext: write jin.toml by hand\n",
        ),
    ];
    for (json, no_learn, outcome, code, stdout) in rows {
        let world = Fake(outcome, Cell::new(None));
        let a = verb_init(&InitArgs { json, no_learn }, &world, Path::new("/r"));
        assert_eq!((a.code, a.stdout.as_str()), (code, stdout), "json {json}");
        assert_eq!(a.savings, None);
        assert_eq!(world.1.get(), Some(no_learn), "json {json}: the seam's no_learn");
    }
}
