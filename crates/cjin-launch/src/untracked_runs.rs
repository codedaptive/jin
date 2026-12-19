use super::{Completed, Report};

pub(super) fn untracked_runs(report: &mut Report, done: &Completed) {
    for file in &done.run.untracked {
        let notice = format!(" reads {file}, which git does not track. Track it, or declare it as outside in jin.toml. Its result is not kept.");
        if !report.findings.iter().any(|line| line.ends_with(&notice)) {
            report.findings.push(format!("{}{notice}", done.case.id));
        }
    }
}

#[cfg(test)]
#[path = "untracked_runs_tests.rs"]
mod untracked_runs_tests;
