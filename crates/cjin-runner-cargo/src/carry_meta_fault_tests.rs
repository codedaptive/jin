// codechi:test zut
use crate::call_store::fixture::with_reads;
use cjin_runner::{MetFault, RunFault, StopKind};
use std::time::{Duration, Instant};

#[test]
fn an_owner_gets_the_fault_of_the_root_it_asked() {
    let start = Instant::now();
    for (name, workspace, recorded, owner, left) in [
        ("cargo metadata failed", Ok("/w"), vec![("r", "own", 1), ("/w", "metadata", 2)], "p",
            [vec!["t: t: own"], vec!["t: t: metadata"], vec![]]),
        ("the version question failed", Ok("/w"), vec![("r", "version", 1)], "p",
            [vec!["t: t: version"], vec!["t: t: version"], vec![]]),
        ("the workspace is not known", Err("cut"), vec![("r", "workspace", 1), ("/w", "other", 2)], "p",
            [vec!["t: t: workspace"], vec!["t: t: workspace"], vec!["t: t: other"]]),
        ("the owner is the root, cargo metadata failed", Ok("/w"), vec![("/w", "metadata", 1)], "r",
            [vec!["t: t: metadata"], vec![], vec![]]),
        ("the owner is the root, the version question failed", Ok("/w"), vec![("r", "version", 1)], "r",
            [vec!["t: t: version"], vec![], vec![]]),
    ] {
        with_reads(Ok(None), |runner| {
            let workspace = workspace.map(Into::into).map_err(|cut: &str| RunFault::Stopped(StopKind::Bound, cut.into()).into());
            runner.workspaces.lock().unwrap().insert("r".into(), workspace);
            for (key, cause, seconds) in recorded {
                let met = start + Duration::from_secs(seconds);
                runner.bound_faults.record(key, MetFault::new("t", "t", cause, "tool-failed", met));
            }
            runner.carry_meta_fault("r", owner);
            let causes = ["r", "p", "/w"].map(|key| {
                std::iter::from_fn(|| runner.bound_faults.take(key)).map(|fault| fault.cause).collect::<Vec<_>>()
            });
            assert_eq!(causes, left, "{name}");
        });
    }
}
