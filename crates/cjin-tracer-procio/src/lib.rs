//! Execute a traced process in a scratch home.
use cjin_tracer::{Traced, Tracer};
use procio::{CleanRun, Cmd, Outcome, ReadKind, RunSpec};
use std::path::Path;
use std::time::Duration;
/// Runs commands with procio and translates its trace into input kinds.
pub struct Procio;
impl Tracer for Procio {
    fn trace(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        keep: &[String],
        env: &[(String, String)],
        limit: Duration,
        tools: Option<&Path>,
    ) -> Traced {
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
        let unseen = run.unseen.iter().map(|u| {
            #[cfg(target_os = "macos")]
            if let Some(copy) = run.tool_copies.get(&u.program) {
                let reason = copy.as_ref().err().map(String::as_str).unwrap_or("the signed copy did not load the tracer");
                return format!("{} ({reason}) (Protected)", u.program.display());
            }
            format!("{} ({:?})", u.program.display(), u.why)
        }).collect();
        let result = Traced {
            code,
            why,
            output,
            wall: run.report.wall,
            reads: run.read,
            kinds: run
                .kinds
                .into_iter()
                .map(|(path, kind)| {
                    (
                        path,
                        match kind {
                            ReadKind::Probe => cjin_rows::STAT,
                            ReadKind::List => cjin_rows::LIST,
                            ReadKind::Open => cjin_rows::WT,
                        },
                    )
                })
                .collect(),
            leftovers: run.leftovers,
            unseen,
        };
        #[cfg(target_os = "macos")]
        let mut result = result;
        #[cfg(target_os = "macos")]
        for (original, copy) in run.tool_copies {
            if copy.is_ok() {
                result.reads.insert(original.clone());
                result.kinds.insert(original, cjin_rows::PROGRAM);
            }
        }
        result
    }
}
