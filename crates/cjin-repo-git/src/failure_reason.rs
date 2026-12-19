use crate::masked_urls::masked_urls;
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;

pub(crate) fn failure_reason(args: &[&str], run: &cjin_runner::GitRun) -> String {
    let stderr = String::from_utf8_lossy(&run.stderr);
    if run.status.code() == Some(128) && stderr.to_lowercase().contains("not a git repository") {
        return "not a working copy".into();
    }
    let message = masked_urls(stderr.trim());
    #[cfg(not(unix))]
    let _ = args;
    #[cfg(unix)]
    if let Some(signal) = run.status.signal() {
        let separator = if message.is_empty() { "" } else { "; " };
        return format!("{message}{separator}git {} was stopped by signal {signal}", masked_urls(&args.join(" ")));
    }
    message
}
