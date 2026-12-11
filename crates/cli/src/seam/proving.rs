//! Proving: the seam between the verbs and the lower crates. ccjin owns this trait: `Wired` answers every verb through
//! the checks, receipts and runners crates.
use super::{InitOutcome, LearnOutcome, RunOutcome, SeamError, Shown};
use crate::args::{InitArgs, LearnArgs, ProvenArgs, ReproduceArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::{CheckReport, ReproduceReport};
use std::path::Path;

/// Everything the verbs need from the lower crates, for the repository holding `folder`.
pub trait Proving {
    /// Every check declared in the repository holding `folder`, or the problems in its check files. `Wired` reads
    /// and checks every tracked jin.toml with the checks crate (REQ-CHECKS).
    fn checks(&self, folder: &Path) -> Result<Vec<CheckReport>, SeamError>;

    /// The selected checks' answers from their receipts, with what changed since each; no check runs. `Wired`
    /// answers it from the receipts the store knows of; unless `--anywhere` it asks this machine's tools their versions
    /// (REQ-RECEIPTS).
    fn status(&self, folder: &Path, args: &StatusArgs) -> Result<Vec<CheckReport>, SeamError>;

    /// The proof at `args.commit`, from that commit's own receipts. `Wired` reads any commit from the commit alone,
    /// through the receipts crate's proof at a commit; under `--here` it asks this machine's tools their versions,
    /// from the working folder (REQ-RECEIPTS).
    fn proven(&self, folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError>;

    /// Runs the selected checks, or the ad-hoc command in `args.adhoc`, where no receipt answers, writing a
    /// receipt per run. `Wired` runs each through the runners crate and keeps its receipt through the receipts
    /// crate's store and directory, one run at a time in the folder (REQ-RUNNERS, REQ-RECEIPTS). A selected check
    /// that covers a path the folder's sparse patterns leave out, or whose own check file or `validation/jin/` is
    /// left out, refuses the whole run with `SeamError::LeftOut`; an ad-hoc command is never refused.
    fn run(&self, folder: &Path, args: &RunArgs) -> Result<RunOutcome, SeamError>;

    /// One receipt for `args.target`: by its id, from validation/jin/ or the store, or, for a declared check of
    /// that id, the receipt standing for the check's code now (for a `fresh` check, its newest receipt with its age,
    /// which answers nothing); its log or its test names only when asked. `None` when no receipt has that id and no
    /// check's receipt stands. It runs no check. `Wired` answers it through the receipts crate's directory, store
    /// and standing (REQ-RECEIPTS), asking a check's tools their versions unless under `--anywhere`.
    fn show(&self, folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError>;

    /// Runs one check again at a commit, in a clean checkout, and compares it with the receipt `args.receipt` names
    /// or with `args.claim`, writing a receipt that says what it repeated, unless the receipt cannot be reproduced from
    /// its commit (spec s14). `Wired` overrides it through the runners crate's reproduce and the receipts crate's
    /// store; by default a seam does not reproduce and answers `SeamError::Broke`.
    fn reproduce(&self, _folder: &Path, _args: &ReproduceArgs) -> Result<ReproduceReport, SeamError> {
        Err(SeamError::Broke("this seam does not reproduce".to_string()))
    }

    /// Sets up the repository holding `folder` for ccjin: a jin.toml proposed from its build files when none is at its
    /// top, validation/jin/ and the .gitattributes line `validation/jin/** -diff merge=binary`. Init makes a learning
    /// run of each proposed check before writing it (spec s4) unless `args.no_learn` (`--no-learn`). `Wired` overrides
    /// it through the checks crate's proposal and the runners crate's learning run; by default a seam does not init and
    /// answers `SeamError::Broke`.
    fn init_with(&self, _folder: &Path, _args: &InitArgs) -> Result<InitOutcome, SeamError> {
        Err(SeamError::Broke("this seam does not init".to_string()))
    }

    /// Runs each selected check whole under the tracer, once, and on macOS a cargo build once more as spec s8 says,
    /// and answers one outcome per check: the paths its runs read that its cover leaves out, the programs whose reads
    /// were not seen, and its verdict. It writes no receipt. For a results-file (junit) check, the runners crate first
    /// moves an earlier results file into the repository's `.jin/moved-results/`, where it is kept until `ccjin clean`
    /// removes it by its move age, and the report names it. The run's own results file stays where the check wrote
    /// it. `Wired` overrides it through the runners crate's learning run (`runners::learn_check`); by default a seam
    /// does not learn and answers `SeamError::Broke`.
    fn learn(&self, _folder: &Path, _args: &LearnArgs) -> Result<Vec<LearnOutcome>, SeamError> {
        Err(SeamError::Broke("this seam does not learn".to_string()))
    }

    /// Removes from the store `.jin/` of the repository holding `folder` each log and each moved results file older
    /// than `max_age_ms`, and no receipt: receipts are kept (spec s6 `ccjin clean`, s7); opening the store also
    /// empties dead writers' `tmp/` entries and can rewrite a stale index. Answers what was removed and what could not
    /// be removed or listed, each with why, every path repository-relative (`.jin/`-prefixed), the logs first and then
    /// the moved results. `Wired` overrides it through the receipts crate's `Store::sweep_report`; by default a seam
    /// does not clean and answers `SeamError::Broke`.
    fn clean(&self, _folder: &Path, _max_age_ms: u64) -> Result<receipts::Swept, SeamError> {
        Err(SeamError::Broke("this seam does not clean".to_string()))
    }
}
