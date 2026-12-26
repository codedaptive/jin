// codechi:test zut
use crate::left_out_paths::LeftOutPaths;
use crate::sparse_paths::sparse_paths;
use cjin_repo::{CommitAnswer, FileStates, Files, Repository};
use cjin_runner::{RunFault, StopKind};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

struct Sparse {
    left_out: Result<BTreeSet<String>, RunFault>,
    files: Result<BTreeSet<String>, RunFault>,
    files_read: Cell<bool>,
}

impl Repository for Sparse {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> {
        Ok(None)
    }

    fn files(&self, _: &Path) -> Result<Files, RunFault> {
        self.files_read.set(true);
        self.files.clone().map(|tracked| Files { tracked, ..Files::default() })
    }

    fn left_out_files(&self, _: &Path) -> Result<BTreeSet<String>, RunFault> { self.left_out.clone() }
    fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { unreachable!() }
    fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer { unreachable!() }
}

#[test]
fn reads_left_out_then_tracked_and_stops_at_the_bound() {
    let set = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    let tracked = || Ok(set(&["tests/a", "tests/b"]));
    let paths = |left_out: &[&str], tracked: &[&str], folders: &[&str]| LeftOutPaths { left_out: set(left_out), tracked: set(tracked), folders: set(folders) };
    let failed = |text: &str| RunFault::Failed(text.to_owned());
    let stopped = |kind: StopKind, text: &str| RunFault::Stopped(kind, text.to_owned());
    let cause = "4:unavailable";
    let told = "git ls-files was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let bound_stop = "git ls-files was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let left_out_cut = "the left-out read was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let passed = Some(Instant::now());
    let ahead = Some(Instant::now() + Duration::from_secs(600));
    for (label, left_out, files, within, expected, read, files_read) in [
        ("partial", Ok(set(&["tests/a"])), tracked(), ahead, paths(&["tests/a"], &["tests/a", "tests/b"], &[]), Ok(()), true),
        ("whole", Ok(set(&["tests/a", "tests/b"])), tracked(), None, paths(&["tests/a", "tests/b"], &["tests/a", "tests/b"], &["tests"]), Ok(()), true),
        ("nothing left out", Ok(set(&[])), Err(failed("not read")), None, paths(&[], &[], &[]), Ok(()), false),
        ("left-out read error", Err(failed("unavailable")), tracked(), None, paths(&[], &[], &[]), Err(failed(cause)), false),
        ("files read error", Ok(set(&["tests/a"])), Err(failed("unavailable")), None, paths(&["tests/a"], &[], &[]), Err(failed(cause)), true),
        ("files read error already coded", Ok(set(&["tests/a"])), Err(failed("4:unavailable")), None, paths(&["tests/a"], &[], &[]), Err(failed(cause)), true),
        ("left-out read told to stop", Err(stopped(StopKind::Ended, told)), tracked(), None, paths(&[], &[], &[]), Err(stopped(StopKind::Ended, told)), false),
        ("files read told to stop", Ok(set(&["tests/a"])), Err(stopped(StopKind::Ended, told)), None, paths(&["tests/a"], &[], &[]), Err(stopped(StopKind::Ended, told)), true),
        ("left-out read stopped at the bound", Err(stopped(StopKind::Bound, bound_stop)), tracked(), None, paths(&[], &[], &[]), Err(stopped(StopKind::Bound, bound_stop)), false),
        ("files read stopped at the bound", Ok(set(&["tests/a"])), Err(stopped(StopKind::Bound, bound_stop)), None, paths(&["tests/a"], &[], &[]), Err(stopped(StopKind::Bound, bound_stop)), true),
        ("bound passed after the left-out read", Ok(set(&["tests/a"])), tracked(), passed, paths(&["tests/a"], &[], &[]), Err(stopped(StopKind::Bound, left_out_cut)), false),
    ] {
        let repo = Sparse { left_out, files, files_read: Cell::new(false) };
        let (got, got_read) = sparse_paths(&repo, Path::new("/work"), within);
        assert_eq!(got, expected, "{label}");
        assert_eq!(got_read, read, "{label}");
        assert_eq!(repo.files_read.get(), files_read, "{label}");
    }
}
