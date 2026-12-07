use super::{dispatch, help_text};
use crate::args::{ChecksArgs, CleanArgs, Command, InitArgs, ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::build_id::this_build;
use crate::report::CheckReport;
use crate::seam::{InitOutcome, Proving, RunOutcome, SeamError, Shown};
use std::path::Path;

/// A seam whose every method fails naming itself as a missing tool, so an answer shows which method a verb reached.
struct Named;

fn missing(tool: &str) -> SeamError {
    SeamError::NotAvailable { tool: tool.into() }
}

impl Proving for Named {
    fn checks(&self, _: &Path) -> Result<Vec<CheckReport>, SeamError> {
        Err(missing("checks-method"))
    }
    fn status(&self, _: &Path, _: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        Err(missing("status-method"))
    }
    fn proven(&self, _: &Path, _: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        Err(missing("proven-method"))
    }
    fn show(&self, _: &Path, _: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        Err(missing("show-method"))
    }
    fn run(&self, _: &Path, _: &RunArgs) -> Result<RunOutcome, SeamError> {
        Err(missing("run-method"))
    }
    fn init_with(&self, _: &Path, _: &InitArgs) -> Result<InitOutcome, SeamError> {
        Err(missing("init-method"))
    }
    fn clean(&self, _: &Path, _: u64) -> Result<receipts::Swept, SeamError> {
        Err(missing("clean-method"))
    }
}

#[test]
fn help_prints_the_help_and_exits_0() {
    let a = dispatch(&Command::Help, &Named, Path::new("/r"), None, None, 0);
    assert_eq!((a.stdout.as_str(), a.code), (help_text(), 0));
}

#[test]
fn version_is_one_line_naming_ccjin() {
    let a = dispatch(&Command::Version, &Named, Path::new("/r"), None, None, 0);
    assert_eq!(a.code, 0);
    assert_eq!(a.stdout, format!("ccjin {} (build {})\n", env!("CARGO_PKG_VERSION"), this_build()));
}

#[test]
fn each_verb_reaches_its_own_seam_method() {
    let stats = dispatch(&Command::Stats(Default::default()), &Named, Path::new("/r"), None, None, 0);
    assert_eq!(stats.code, 0);
    assert_eq!(stats.stdout, "no record of ccjin run on this machine yet: each ccjin run adds one line to runs.jsonl, unless stats = false in ~/.config/ccjin/config.toml\nnext: ccjin run\n");
    let cases = [
        (Command::Run(RunArgs::default()), "ccjin: run cannot finish: run-method is not installed\n"),
        (Command::Status(StatusArgs::default()), "ccjin: status cannot finish: status-method is not installed\n"),
        (
            Command::Proven(ProvenArgs { commit: "HEAD".into(), ..Default::default() }),
            "ccjin: proven cannot finish: proven-method is not installed\n",
        ),
        (Command::Checks(ChecksArgs::default()), "ccjin: checks cannot finish: checks-method is not installed\n"),
        (Command::Show(ShowArgs::default()), "ccjin: show cannot finish: show-method is not installed\n"),
        (Command::Init(InitArgs::default()), "ccjin: init cannot finish: init-method is not installed\n"),
        (Command::Clean(CleanArgs::default()), "ccjin: clean cannot finish: clean-method is not installed\n"),
    ];
    for (cmd, start) in cases {
        let a = dispatch(&cmd, &Named, Path::new("/r"), None, None, 0);
        assert_eq!(a.code, 3);
        assert!(a.stdout.starts_with(start), "{cmd:?}: {}", a.stdout);
    }
}
