use crate::{kept_names, kinds, outcome_traced, test_tmp};
use cjin_tracer::{NoTempFolder, Traced, Tracer};
use procio::{CleanRun, Cmd, ReadKind, RunSpec};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub struct ProcioIn {
    pub scratch: PathBuf,
}

impl Tracer for ProcioIn {
    fn trace(
        &self,
        program: &OsStr,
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
        program: &OsStr,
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
            let outer = std::env::var_os("JIN_TOOLS").map(PathBuf::from);
            let dirs = std::env::split_paths(&inherited).filter(|dir| Some(dir) != outer.as_ref());
            let path = std::env::join_paths(dirs).unwrap_or(inherited);
            cmd.env.push(("PATH".into(), path));
            #[cfg(target_os = "macos")]
            cmd.env.push(("JIN_UNSEEN".into(), cjin_tracer::ACCEPTED_UNSEEN.join(":").into()));
            cmd.env.push(("JIN_TOOLS".into(), tools.as_os_str().to_owned()));
        }
        let no_temp = |failure: NoTempFolder, wall| Traced {
            why: format!("{} could not start: {}", program.to_string_lossy(), failure.message),
            no_temp_folder: Some(failure), wall,
            ..Default::default()
        };
        let (n, claimed) = test_tmp::test_tmp(&self.scratch);
        let (linked, tmp) = match claimed {
            Ok(pair) => pair,
            Err(error) => return no_temp(NoTempFolder {
                folder: self.scratch.clone(), kind: error.kind(),
                message: error.to_string(), met: Instant::now(),
            }, Duration::ZERO),
        };
        cmd.env.push(("TMPDIR".into(), tmp.clone().into_os_string()));
        let log = self.scratch.join(format!("cjin-run-{}-{n}.log", std::process::id()));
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
        let clean = CleanRun {
            keep_env: Some(kept_names::kept_names(cfg!(windows), keep)),
            scratch_home: true,
        };
        let run = procio::run_traced(&spec, &clean);
        let output = take_log(&log);
        procio::remove_entry(&tmp, true);
        if let Some(procio::NoTempFolder { folder, kind, message }) = run.report.no_temp_folder {
            return no_temp(NoTempFolder {
                folder, kind, message, met: run.report.start_failed.unwrap_or_else(Instant::now),
            }, run.report.wall);
        }
        let mut created: BTreeSet<_> = run.kinds.iter()
            .filter(|(_, k)| **k == ReadKind::Create).map(|(p, _)| p.clone()).collect();
        created.insert(tmp);
        created.insert(linked);
        let outcome = outcome_traced::outcome_traced(
            &run.report.outcome, run.report.start_failed, program, quiet, limit,
        );
        let unseen = run.unseen.iter().map(|u| {
            #[cfg(target_os = "macos")]
            if let Some(copy) = run.tool_copies.get(&u.program)
                .filter(|_| matches!(u.why, procio::UnseenWhy::Protected | procio::UnseenWhy::NotInjected))
            {
                let reason = copy.as_ref().err().map(String::as_str).unwrap_or("the signed copy did not load the tracer");
                return format!("{} ({reason}) (Protected)", u.program.display());
            }
            crate::unseen_entry::unseen_entry(u, run.report.tracer_fault.as_ref().map(|(_, text)| text.as_str()))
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
            output,
            wall: run.report.wall,
            seen: run.report.seen,
            ended_by_jin: run.report.ended_by_jin,
            reads: run.read,
            created,
            writes: run.kinds.iter().filter(|(_, kind)| **kind >= ReadKind::Write).map(|(path, _)| path.clone()).collect(),
            kinds: kinds::kinds(run.kinds),
            processes: run.processes.into_iter().map(|(pid, p)| (pid, cjin_tracer::Process {
                writes: p.paths.iter().filter(|(_, kind)| **kind >= ReadKind::Write).map(|(path, _)| path.clone()).collect(),
                parent: p.parent, image: p.image, paths: kinds::kinds(p.paths),
            })).collect(),
            unseen,
            ..outcome
        }
    }
}

fn take_log(log: &Path) -> String {
    let output = String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).into_owned();
    let _ = std::fs::remove_file(log);
    output
}
