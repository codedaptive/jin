use super::non_colocated_jj::non_colocated_jj;
use super::wired_checks::wired_checks;
use super::wired_clean::wired_clean;
use super::wired_init::wired_init;
use super::wired_learn::wired_learn;
use super::wired_proven::wired_proven;
use super::wired_reproduce::wired_reproduce;
use super::wired_run::wired_run;
use super::wired_show::wired_show;
use super::wired_status::wired_status;
use super::{InitOutcome, LearnOutcome, Proving, RunOutcome, SeamError, Shown};
use crate::args::{InitArgs, LearnArgs, ProvenArgs, ReproduceArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::{CheckReport, ReproduceReport};
use std::path::Path;

pub struct Wired;

impl Proving for Wired {
    fn checks_reply(&self, folder: &Path) -> Result<(Vec<CheckReport>, Vec<String>), SeamError> {
        readable(folder)?;
        wired_checks(folder)
    }

    fn status(&self, folder: &Path, args: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        readable(folder)?;
        wired_status(folder, args)
    }

    fn proven(&self, folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        readable(folder)?;
        wired_proven(folder, args)
    }

    fn run(&self, folder: &Path, args: &RunArgs) -> Result<RunOutcome, SeamError> {
        readable(folder)?;
        wired_run(folder, args)
    }

    fn show(&self, folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        readable(folder)?;
        wired_show(folder, args)
    }

    fn reproduce(&self, folder: &Path, args: &ReproduceArgs) -> Result<ReproduceReport, SeamError> {
        readable(folder)?;
        wired_reproduce(folder, args)
    }

    fn init_with(&self, folder: &Path, args: &InitArgs) -> Result<InitOutcome, SeamError> {
        readable(folder)?;
        wired_init(folder, !args.no_learn)
    }

    fn learn(&self, folder: &Path, args: &LearnArgs) -> Result<Vec<LearnOutcome>, SeamError> {
        readable(folder)?;
        wired_learn(folder, args)
    }

    fn clean(&self, folder: &Path, max_age_ms: u64) -> Result<receipts::Swept, SeamError> {
        readable(folder)?;
        wired_clean(folder, max_age_ms)
    }
}

fn readable(folder: &Path) -> Result<(), SeamError> {
    let full = std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
    non_colocated_jj(&full, &|p| p.exists())
}
