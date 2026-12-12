use std::path::{Path, PathBuf};
use std::time::Duration;

use checks::Check;
use procio::{Cmd, Measured, Outcome, RunReport, RunSpec};

use super::shared_groups::shared_groups;
use super::SharedBuild;
use crate::Watch;

pub(crate) fn run_shared_builds_with(
    checks: &[Check],
    repo_root: &Path,
    watch: &Watch,
    log: &dyn Fn(&[String]) -> PathBuf,
    start: &dyn Fn(&RunSpec) -> Measured<RunReport>,
) -> Vec<SharedBuild> {
    let mut builds = Vec::new();
    for group in shared_groups(checks, repo_root) {
        let words = group.words;
        let cmd = Cmd {
            args: words[1..].iter().map(Into::into).collect(),
            cwd: Some(group.folder),
            env: group.env.into_iter().map(|(key, value)| (key.into(), value.into())).collect(),
            ..Cmd::new(&words[0])
        };
        let spec = RunSpec {
            limit: group.limit_secs.map(Duration::from_secs),
            hang_window: Duration::from_secs(group.idle_secs),
            kill_grace: watch.kill_grace,
            tick: watch.tick,
            alive_every: watch.alive_every,
            pass_through: watch.pass_through,
            ..RunSpec::new(cmd, log(&group.ids))
        };
        let report = start(&spec).run;
        builds.push(SharedBuild {
            checks: group.ids,
            words,
            wall: report.wall,
            built: matches!(report.outcome, Outcome::Exited { code: 0 }),
        });
    }
    builds
}
