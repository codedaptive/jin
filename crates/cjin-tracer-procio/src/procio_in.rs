use crate::map_run::map_run;
use crate::{kept_names, outcome_traced, test_tmp, trace_spec};
use cjin_tracer::{NoTempFolder, Traced, Tracer};
use procio::{CleanRun, Cmd};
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
        let spec = trace_spec::trace_spec(cmd, log.clone(), limit);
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
        let outcome = outcome_traced::outcome_traced(
            &run.report.outcome, run.report.start_failed, run.report.limit_met, program, limit,
        );
        let mut traced = map_run(run, outcome);
        traced.output = output;
        traced.created.extend([tmp, linked]);
        traced
    }
}

fn take_log(log: &Path) -> String {
    let output = String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).into_owned();
    let _ = std::fs::remove_file(log);
    output
}
