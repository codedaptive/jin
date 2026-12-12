//! run_main_env with no HOME and an empty caller's environment, so nothing is read or written on disk and MOOT is
//! never reached; the HOME cases are the zone integration tests.
use crate::args::{ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::build_id::this_build;
use crate::moot::MootEnv;
use crate::report::{CheckReport, Verdict};
use crate::run_main_env;
use crate::savings::RunCount;
use crate::seam::{Proving, RunOutcome, SeamError, Shown};
use std::path::Path;
use receipts::Verdict as R;

/// A seam whose run answers one proven check from a receipt of 4,000 characters; the other verbs are not asked.
struct OneAnswered;

impl Proving for OneAnswered {
    fn checks_reply(&self, _: &Path) -> Result<(Vec<CheckReport>, Vec<String>), SeamError> {
        unreachable!()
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
        Ok(RunOutcome {
            reports: vec![CheckReport {
                id: "unit".into(),
                kind: "test".into(),
                verdict: Verdict::Receipt(R::Proven),
                answered: true,
                ..Default::default()
            }],
            counts: vec![RunCount { check: "unit".into(), chars: 4_000, wall_seconds: Some(5.0), ran: false, ..Default::default() }],
            ..Default::default()
        })
    }
}

/// A seam with no git: every verb that reaches it cannot finish.
struct NoGit;

impl Proving for NoGit {
    fn checks_reply(&self, _: &Path) -> Result<(Vec<CheckReport>, Vec<String>), SeamError> {
        Err(SeamError::NotAvailable { tool: "git".into() })
    }
    fn status(&self, _: &Path, _: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        Err(SeamError::NotAvailable { tool: "git".into() })
    }
    fn proven(&self, _: &Path, _: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        Err(SeamError::NotAvailable { tool: "git".into() })
    }
    fn show(&self, _: &Path, _: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        Err(SeamError::NotAvailable { tool: "git".into() })
    }
    fn run(&self, _: &Path, _: &RunArgs) -> Result<RunOutcome, SeamError> {
        Err(SeamError::NotAvailable { tool: "git".into() })
    }
}

fn call(world: &dyn Proving, args: &[&str], session: Option<&str>) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let moot = MootEnv::default();
    let code = run_main_env(&args, world, Path::new("/repo"), None, None, session, None, 0, &moot, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn a_usage_error_prints_what_and_the_fix_as_next() {
    let (code, out, err) = call(&NoGit, &["frobnicate"], None);
    assert_eq!(code, 2);
    assert_eq!(out, "ccjin: unknown verb frobnicate\nnext: ccjin help\n");
    assert_eq!(err, "");
}

#[test]
fn a_usage_error_under_json_is_one_object() {
    let (code, out, _) = call(&NoGit, &["run", "--json", "--reach", "main"], None);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "{\"error\":\"usage\",\"what\":\"--reach is not in this build of ccjin\",\"fix\":\"run without --reach\",\
         \"exit\":2,\"next\":\"run without --reach\"}\n"
    );
}

#[test]
fn run_reach_usage_error_has_no_runs_line() {
    let args = ["run".to_string(), "--reach".to_string(), "main".to_string()];
    let error = crate::args::parse_args(&args).unwrap_err();
    let answer = crate::verbs::usage_answer(&error, false);
    assert_eq!(answer.code, 2);
    assert_eq!(answer.runs, None);
}

#[test]
fn a_text_run_puts_the_line_first_and_the_answer_after_it() {
    let (code, out, err) = call(&OneAnswered, &["run"], Some("s"));
    assert_eq!(code, 0);
    assert_eq!(err, "");
    let (first, rest) = out.split_once('\n').unwrap();
    assert!(first.starts_with("[ccjin] tokens saved ≈ "));
    assert!(first.contains("vs the raw output of 1 run(s) ≈ 1,000 tok (estimate)"));
    assert!(rest.starts_with("unit  test  proven"));
    assert!(rest.ends_with("next: nothing to do: every selected check is proven\n"));
}

#[test]
fn a_json_run_has_no_line_and_carries_saved() {
    let (code, out, _) = call(&OneAnswered, &["run", "--json"], Some("s"));
    assert_eq!(code, 0);
    assert!(out.starts_with("{\"verb\":\"run\","));
    assert!(out.contains(",\"saved\":{\"counted\":[{\"check\":\"unit\",\"chars\":4000,\"ran\":false}]"));
    assert!(!out.contains("[ccjin]"));
    assert_eq!(out.lines().count(), 1);
}

#[test]
fn a_verb_that_cannot_finish_exits_3_with_a_next_step_and_no_line() {
    let (code, out, err) = call(&NoGit, &["status"], None);
    assert_eq!(code, 3);
    assert_eq!(out, "ccjin: status cannot finish: git is not installed\nnext: install git\n");
    assert!(!out.contains("[ccjin]"));
    assert_eq!(err, "");
}

#[test]
fn version_prints_one_line_and_exits_0() {
    let (code, out, _) = call(&NoGit, &["--version"], None);
    assert_eq!(code, 0);
    assert_eq!(out, format!("ccjin {} (build {})\n", env!("CARGO_PKG_VERSION"), this_build()));
}
