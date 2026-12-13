//! One traced run of a command.

use procio::{CleanRun, Cmd, Outcome, RunSpec};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// What a traced command did: its exit code (None when it did not exit by itself), its output, how long it took,
/// what it read, and the programs the tracer could not see.
pub struct Traced {
    pub code: Option<i32>,
    pub why: String,
    pub output: String,
    pub wall: Duration,
    pub reads: BTreeSet<PathBuf>,
    pub kinds: std::collections::BTreeMap<PathBuf, procio::ReadKind>,
    pub unseen: Vec<String>,
}

/// Runs `program args` in `cwd` traced, with a fresh scratch home, Jin's program copies (`tools`) first on `PATH`,
/// only `PATH` and `keep` inherited, a fixed
/// locale and time zone plus `env`, and a deadline of `limit`.
pub fn traced_with(program: &str, args: &[String], cwd: &Path, keep: &[String], env: &[(String, String)], limit: Duration, tools: Option<&Path>) -> Traced {
    let mut cmd = Cmd::new(program);
    cmd.args = args.iter().map(Into::into).collect();
    cmd.cwd = Some(cwd.to_path_buf());
    for (k, v) in [("LANG", "C.UTF-8"), ("LC_ALL", "C.UTF-8"), ("TZ", "UTC")] {
        cmd.env.push((k.into(), v.into()));
    }
    cmd.env.extend(env.iter().map(|(k, v)| (k.into(), v.into())));
    if let Some(tools) = tools {
        let path = format!("{}:{}", tools.display(), std::env::var("PATH").unwrap_or_default());
        cmd.env.push(("PATH".into(), path.into()));
        cmd.env.push(("JIN_TOOLS".into(), tools.as_os_str().to_owned()));
    }
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    // A short temporary folder of the test's own: Unix socket paths are limited to about 100 bytes, and the
    // scratch home's folder is long.
    let tmp = std::path::PathBuf::from(format!("/tmp/cj-{}-{n}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    cmd.env.push(("TMPDIR".into(), tmp.clone().into_os_string()));
    let log = std::env::temp_dir().join(format!("cjin-run-{}-{n}.log", std::process::id()));
    let spec = RunSpec {
        cmd,
        log: log.clone(),
        stderr_log: None,
        limit: Some(limit),
        hang_window: limit,
        kill_grace: Duration::from_secs(2),
        tick: Duration::from_millis(50),
        alive_every: None,
        pass_through: false,
    };
    let mut kept: Vec<std::ffi::OsString> = vec!["PATH".into()];
    kept.extend(keep.iter().map(Into::into));
    let run = procio::run_traced(&spec, &CleanRun { keep_env: Some(kept), scratch_home: true });
    let output = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = std::fs::remove_file(&log);
    let _ = std::fs::remove_dir_all(&tmp);
    let (code, why) = match &run.report.outcome {
        Outcome::Exited { code } => (Some(*code), String::new()),
        Outcome::Hung => (None, "it stopped answering".to_string()),
        Outcome::OverLimit => (None, format!("it passed its {} s deadline", limit.as_secs())),
        Outcome::KilledByOther { signal } => (None, format!("signal {signal}")),
        Outcome::NotInstalled => (None, format!("{program} is not installed")),
        Outcome::CouldNotStart { reason } => (None, format!("{program} could not start: {reason}")),
    };
    let unseen = run.unseen.iter().map(|u| format!("{} ({:?})", u.program.display(), u.why)).collect();
    Traced { code, why, output, wall: run.report.wall, reads: run.read, kinds: run.kinds, unseen }
}
