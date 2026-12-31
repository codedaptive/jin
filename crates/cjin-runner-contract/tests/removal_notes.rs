// codechi:test zit
use cjin_cases::JinConfig;
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner_cargo::Cargo;
use cjin_runner_swift::Swift;

#[test]
fn runner_notes_drain_removal_failures() {
    let dir = tempfile::tempdir().unwrap();
    let config = JinConfig::default();
    let tracked = Default::default();
    let evaluator = Evaluator::new(dir.path()).set_up().unwrap();
    let tracer = tracer_fake::Fake::new([]);
    let state = dir.path().join("state");
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &evaluator,
        state: &state, tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let cargo = Cargo::new(ctx);
    let swift = Swift::new(ctx, None);
    let cargo_notes = || cargo.notes();
    let swift_notes = || swift.notes();
    for (name, notes) in [("cargo", &cargo_notes as &dyn Fn() -> Vec<String>), ("swift", &swift_notes)] {
        let path = dir.path().join(format!("{name}-unremoved"));
        let prefix = format!("could not remove {}: ", path.display());
        procio::note_removal(&path, Err(std::io::ErrorKind::PermissionDenied.into()));
        let first = notes();
        assert!(first.contains(&format!("{prefix}permission denied")), "{name}: {first:?}");
        let second = notes();
        assert!(!second.iter().any(|line| line.starts_with(&prefix)), "{name}: {second:?}");
    }
}
