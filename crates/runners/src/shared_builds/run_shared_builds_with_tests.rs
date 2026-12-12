use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::Duration;

use checks::{Check, Cover, Kind};
use procio::{Measured, Outcome, RunReport, RunSpec};

use super::run_shared_builds_with::run_shared_builds_with;
use crate::Watch;

#[test]
fn starts_once_per_group_and_reports_only_success_as_built() {
    let watch = Watch {
        tick: Duration::from_millis(30), kill_grace: Duration::from_secs(4),
        alive_every: Some(Duration::from_secs(9)), pass_through: true,
    };
    let checks = ["a", "b", "c", "d"].map(|id| {
        let run = vec!["cargo".into(), "test".into(), format!("-p{id}")];
        let mut check = Check::new(id.into(), "x/jin.toml".into(), run, Kind::Test, Cover::Repository);
        check.runner = Some("cargo".into());
        check.idle_secs = 7;
        check.limit_secs = Some(25);
        check.env.insert("MODE".into(), if id < "c" { "one" } else { "two" }.into());
        check
    });
    let log = |ids: &[String]| PathBuf::from(ids.join("-"));
    for (outcome, built) in [
        (Outcome::Exited { code: 0 }, true), (Outcome::Exited { code: 101 }, false),
        (Outcome::Hung, false), (Outcome::NotInstalled, false),
    ] {
        let calls = RefCell::new(Vec::new());
        let start = |spec: &RunSpec| {
            calls.borrow_mut().push(spec.clone());
            Measured {
                run: RunReport { outcome: outcome.clone(), wall: Duration::from_secs(2), cpu: None },
                other_load: None,
            }
        };
        let root = Path::new("repo");
        assert!(run_shared_builds_with(&checks[..1], root, &watch, &log, &start).is_empty());
        assert!(calls.borrow().is_empty());
        let builds = run_shared_builds_with(&checks, root, &watch, &log, &start);
        let specs = calls.into_inner();
        assert_eq!(specs.len(), 2);
        assert_eq!(builds.len(), 2);
        assert_eq!(specs[1].log, Path::new("c-d"));
        let spec = &specs[0];
        assert_eq!(spec.cmd.program, "cargo");
        assert_eq!(spec.cmd.args, ["test", "--no-run", "-p", "a", "-p", "b"]);
        assert_eq!(spec.cmd.cwd.as_deref(), Some(Path::new("repo/x")));
        assert_eq!(spec.cmd.env, [("MODE".into(), "one".into())]);
        assert_eq!(spec.log, Path::new("a-b"));
        assert_eq!(spec.limit, Some(Duration::from_secs(25)));
        assert_eq!(spec.hang_window, Duration::from_secs(7));
        assert_eq!(spec.tick, Duration::from_millis(30));
        assert_eq!(spec.kill_grace, Duration::from_secs(4));
        assert_eq!(spec.alive_every, Some(Duration::from_secs(9)));
        assert!(spec.pass_through);
        assert_eq!(builds[0].checks, ["a", "b"]);
        assert_eq!(builds[0].words, ["cargo", "test", "--no-run", "-p", "a", "-p", "b"]);
        assert_eq!(builds[0].wall, Duration::from_secs(2));
        assert_eq!(builds[0].built, built, "{outcome:?}");
    }
}
