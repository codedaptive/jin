//! Execute a traced process in a scratch home.
use std::collections::BTreeSet;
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
        self.trace_quiet(program, args, cwd, keep, env, limit, None, tools)
    }

    fn trace_quiet(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        keep: &[String],
        env: &[(String, String)],
        limit: Duration,
        quiet: Option<Duration>,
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
            let inherited = std::env::var_os("PATH").unwrap_or_default();
            let outer = std::env::var_os("JIN_TOOLS").map(std::path::PathBuf::from);
            let dirs = std::env::split_paths(&inherited).filter(|dir| Some(dir) != outer.as_ref());
            let path = std::env::join_paths(std::iter::once(tools.to_owned()).chain(dirs))
                .unwrap_or(inherited);
            cmd.env.push(("PATH".into(), path));
            #[cfg(target_os = "macos")]
            cmd.env.push(("JIN_UNSEEN".into(), cjin_tracer::ACCEPTED_UNSEEN.join(":").into()));
            cmd.env.push(("JIN_TOOLS".into(), tools.as_os_str().to_owned()));
        }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let tmp = std::path::PathBuf::from(format!("/tmp/cj-{}-{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let real_tmp = tmp.canonicalize().ok();
        cmd.env.push(("TMPDIR".into(), tmp.clone().into_os_string()));
        let log = std::env::temp_dir().join(format!("cjin-run-{}-{n}.log", std::process::id()));
        let spec = RunSpec {
            cmd,
            log: log.clone(),
            stderr_log: None,
            limit: Some(limit),
            hang_window: limit,
            quiet,
            kill_grace: Duration::from_secs(2),
            tick: Duration::from_millis(50),
            alive_every: None,
            pass_through: false,
        };
        let mut kept: Vec<std::ffi::OsString> = vec!["PATH".into()];
        kept.extend(keep.iter().map(Into::into));
        let run = procio::run_traced(&spec, &CleanRun { keep_env: Some(kept), scratch_home: true });
        let output = String::from_utf8_lossy(&std::fs::read(&log).unwrap_or_default()).into_owned();
        let _ = std::fs::remove_file(&log);
        let mut created: std::collections::BTreeSet<_> = run.kinds.iter()
            .filter(|(_, k)| **k == ReadKind::Create).map(|(p, _)| p.clone()).collect();
        created.extend(real_tmp);
        let _ = std::fs::remove_dir_all(&tmp);
        created.insert(tmp);
        let (code, why) = match &run.report.outcome {
            Outcome::Exited { code } => (Some(*code), String::new()),
            Outcome::NotLaunched => (None, "Jin was told to stop before it started".to_string()),
            Outcome::Told => (None, "Jin was told to stop".to_string()),
            Outcome::Hung if quiet.is_some() => (None, format!("it wrote nothing for {} s", quiet.unwrap_or_default().as_secs())),
            Outcome::Hung => (None, "it stopped answering".to_string()),
            Outcome::OverLimit => (None, format!("it passed its {} s deadline", limit.as_secs())),
            Outcome::KilledByOther { signal } => (None, format!("signal {signal}")),
            Outcome::NotInstalled => (None, format!("{program} is not installed")),
            Outcome::CouldNotStart { reason } => (None, format!("{program} could not start: {reason}")),
        };
        let unseen = run.unseen.iter().map(|u| {
            #[cfg(target_os = "macos")]
            if let Some(copy) = run.tool_copies.get(&u.program)
                .filter(|_| matches!(u.why, procio::UnseenWhy::Protected | procio::UnseenWhy::NotInjected))
            {
                let reason = copy.as_ref().err().map(String::as_str).unwrap_or("the signed copy did not load the tracer");
                return format!("{} ({reason}) (Protected)", u.program.display());
            }
            format!("{} ({:?})", u.program.display(), u.why)
        }).collect();
        #[cfg(target_os = "macos")]
        let programs = run.tool_copies.into_iter().filter_map(|(path, copy)| {
            copy.ok().map(|hash| (path, hash))
        }).collect();
        #[cfg(not(target_os = "macos"))]
        let programs = Default::default();
        let mut named = std::collections::BTreeMap::<_, BTreeSet<_>>::new();
        for process in run.processes.values().filter(|p| p.parent == std::process::id()) {
            for (name, paths) in &process.named {
                named.entry(name.clone()).or_default().extend(paths.iter().cloned());
            }
        }
        Traced {
            named, programs,
            code,
            signal: match run.report.outcome {
                Outcome::KilledByOther { signal } => Some(signal),
                _ => None,
            },
            told: matches!(run.report.outcome, Outcome::Told | Outcome::NotLaunched),
            refused: matches!(run.report.outcome, Outcome::NotLaunched),
            over_limit: matches!(run.report.outcome, Outcome::OverLimit),
            quiet: quiet.is_some() && matches!(run.report.outcome, Outcome::Hung),
            why,
            output,
            wall: run.report.wall,
            reads: run.read,
            created,
            writes: run.kinds.iter().filter(|(_, kind)| **kind >= ReadKind::Write).map(|(path, _)| path.clone()).collect(),
            kinds: kinds(run.kinds),
            processes: run.processes.into_iter().map(|(pid, p)| (pid, cjin_tracer::Process {
                parent: p.parent, image: p.image, paths: kinds(p.paths),
            })).collect(),
            leftovers: run.leftovers,
            unseen,
        }
    }
}

fn kinds(paths: std::collections::BTreeMap<std::path::PathBuf, ReadKind>)
    -> std::collections::BTreeMap<std::path::PathBuf, &'static str> {
    paths.into_iter().map(|(path, kind)| (path, match kind {
        ReadKind::Probe => cjin_rows::STAT,
        ReadKind::List => cjin_rows::LIST,
        ReadKind::Open | ReadKind::Write | ReadKind::Create => cjin_rows::WT,
    })).collect()
}
