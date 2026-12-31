// codechi:test zit
//! Only the child after exec opens the input. Both runs must see that open.

use super::{helper_cmd, spec, TempDir, HELPER_ARGS};
use procio::{run_traced, CleanRun, Outcome, ReadKind, UnseenWhy};
use std::env;
use std::fs;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn both_runs_see_the_child_after_its_environment_is_cleared() {
    outer_run("intact");
}

#[test]
fn a_lost_inner_report_cannot_pass_after_reopening() {
    outer_run("unlink inner");
}

#[test]
fn a_damaged_outer_report_cannot_pass_on_the_inner_result() {
    outer_run("damage outer");
}

fn outer_run(fault: &str) {
    let files = TempDir::new();
    let input = files.path("input");
    fs::write(&input, "only the child opens this").unwrap();
    trace("nested", &input, fault, &CleanRun::default(), fault == "damage outer");
}

/// Runs in the outer trace and starts a separate trace without inheriting any variables.
pub(super) fn inner_run() {
    let input = PathBuf::from(env::var_os("JIN_TRACE_C").unwrap());
    let fault = env::var("JIN_TRACE_FAULT").unwrap();
    let clean = CleanRun { keep_env: Some(vec![]), scratch_home: false };
    trace("exec", &input, &fault, &clean, fault == "unlink inner");
}

fn trace(role: &str, input: &Path, fault: &str, clean: &CleanRun, lost: bool) {
    let mut cmd = helper_cmd(role);
    cmd.env.push(("JIN_TRACE_C".into(), input.into()));
    cmd.env.push(("JIN_TRACE_FAULT".into(), fault.into()));
    if let Some(dirs) = env::var_os("JIN_TRACE_DIR") {
        cmd.env.push(("JIN_TRACE_PARENTS".into(), dirs));
    }
    let logs = TempDir::new();
    let run = run_traced(&spec(cmd, &logs), clean);
    assert_eq!(
        run.report.outcome, Outcome::Exited { code: 0 }, "{}",
        fs::read_to_string(logs.path("output.log")).unwrap()
    );
    assert_eq!(run.unseen.iter().any(|u| u.why == UnseenWhy::ReadLost), lost, "{:?}", run.unseen);
    assert!(!run.unseen.iter().any(|u| u.program == env::current_exe().unwrap() && u.why == UnseenWhy::Protected));
    if !lost {
        assert!(run.read.contains(input));
        assert_eq!(run.kinds.get(input), Some(&ReadKind::Open));
    }
}

/// Disturbs only this process's own report in the selected test layer, then replaces its image.
pub(super) fn exec_child() {
    let dirs = env::var_os("JIN_TRACE_DIR").unwrap();
    let mut layers = env::split_paths(&dirs).collect::<Vec<_>>();
    let parents = env::var_os("JIN_TRACE_PARENTS").unwrap();
    let inner = layers.pop().unwrap();
    assert_eq!(env::join_paths(&layers).unwrap(), parents);
    let pid = std::process::id().to_string();
    let inner = inner.join(&pid);
    let outer = layers.last().unwrap().join(&pid);
    match env::var("JIN_TRACE_FAULT").unwrap().as_str() {
        "unlink inner" => {
            fs::remove_file(&inner).unwrap();
            // Force a probe before exec closes the unlinked descriptor.
            let _ = fs::metadata(&inner);
        }
        "damage outer" => fs::OpenOptions::new().append(true).open(outer).unwrap().write_all(b"?").unwrap(),
        "intact" => {}
        _ => unreachable!(),
    }
    let error = Command::new(env::current_exe().unwrap())
        .args(HELPER_ARGS)
        .env_clear()
        .env("JIN_TRACE_HELPER_ROLE", "child")
        .env("JIN_TRACE_C", env::var_os("JIN_TRACE_C").unwrap())
        .exec();
    panic!("exec failed: {error}");
}
