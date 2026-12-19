use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::Duration;

pub(crate) struct GitRun {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

pub(crate) fn run_git(dir: &Path, args: &[&str]) -> Result<GitRun, String> {
    let told = || cjin_runner::told_to_stop(&format!("git {}", args.join(" ")));
    if cjin_runner::stop_requested() {
        return Err(told());
    }
    let mut command = Command::new("git");
    command.arg("-C").arg(dir).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cjin_runner::own_group(&mut command).spawn().map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    let pipes = cjin_runner::Pipes::take(&mut child);
    let status = loop {
        if cjin_runner::stop_requested() {
            cjin_runner::stop_tree(&mut child);
            return Err(told());
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(e) => {
                cjin_runner::stop_tree(&mut child);
                return Err(format!("git {}: {e}", args.join(" ")));
            }
        }
    };
    let (stdout, stderr) = pipes.finish();
    Ok(GitRun { status, stdout, stderr })
}
