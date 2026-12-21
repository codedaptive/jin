use std::{collections::BTreeSet, path::Path, process::Command};

pub(crate) fn git_ignores(top: &Path, paths: &[String], end: Option<std::time::Instant>) -> bool {
    let Ok(output) = cjin_runner::run_bounded(
        Command::new("git").arg("-C").arg(top).args(["check-ignore", "--"]).args(paths), end,
    ) else { return false };
    output.status.is_some_and(|status| status.success())
        && output.stdout.lines().map(str::trim).filter(|line| !line.is_empty()).collect::<BTreeSet<_>>()
            == paths.iter().map(String::as_str).collect()
}
