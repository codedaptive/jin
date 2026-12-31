// codechi:test zit
use crate::artifacts::Artifacts;
use crate::evidence_fixture::{evidence, RecordingRows};
use std::{collections::BTreeSet, fs, sync::Arc};

#[test]
fn stage_replaces_the_copy_and_evidence_for_a_relinked_image() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("harness");
    fs::write(&binary, b"v1").unwrap();
    let image = plain_path::canonical(&binary, |_| false).unwrap();
    let state = dir.path().join("state");
    let source = RecordingRows::default();
    let config = cjin_cases::JinConfig::default();
    let tracked = BTreeSet::new();
    let tracer = tracer_fake::Fake::new([]);
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let cargo = crate::Cargo::new(cjin_execution::Execution {
        config: &config, tracked: &tracked, evaluator: &source, state: &state,
        tracer: &tracer, tools: None, events: None, permit: &permit,
    });
    let build = crate::CargoBuild {
        workspace: dir.path().to_owned(), target_dir: dir.path().to_owned(), ..Default::default()
    };
    let unit = |fresh| crate::compilation::Compilation {
        message: serde_json::Value::Null, package: "pkg".into(), image: image.clone(),
        hash: "hash".into(), fresh,
    };
    let trace = evidence("/repo/target/generated");
    cargo.build_evidence.lock().unwrap().record_images(&[unit(false)], &Arc::new(trace.clone()));
    let mut artifacts = Artifacts::default();
    artifacts.stage(&cargo, &build, &binary, &image).unwrap();
    let first = &artifacts.staged[&image];
    assert_eq!(fs::read(&first.copy).unwrap(), b"v1");
    assert_eq!(first.changed_since(&source), None);
    assert_eq!(source.calls.lock().unwrap()[0].2, Some(trace.clone()));

    fs::write(&binary, b"v2").unwrap();
    cargo.build_evidence.lock().unwrap().record_images(&[unit(false)], &Arc::new(trace.clone()));
    artifacts.stage(&cargo, &build, &binary, &image).unwrap();
    let second = &artifacts.staged[&image];
    assert_eq!(fs::read(&second.copy).unwrap(), b"v2");
    assert_eq!(second.changed_since(&source), None);
    assert_eq!(source.calls.lock().unwrap()[1].2, Some(trace));

    fs::write(&binary, b"v3").unwrap();
    let next = evidence("/repo/target/new-generated");
    cargo.build_evidence.lock().unwrap().record_images(&[unit(false)], &Arc::new(next.clone()));
    artifacts.stage(&cargo, &build, &binary, &image).unwrap();
    let third = &artifacts.staged[&image];
    assert_eq!(fs::read(&third.copy).unwrap(), b"v3");
    assert_eq!(third.changed_since(&source), None);
    assert_eq!(source.calls.lock().unwrap()[2].2, Some(next));

    fs::write(&binary, b"v4").unwrap();
    cargo.build_evidence.lock().unwrap().record_images(
        &[unit(true)], &Arc::new(evidence("/repo/target/fresh")),
    );
    assert_eq!(cargo.build_evidence.lock().unwrap().by_image[&image].as_ref(), &evidence("/repo/target/new-generated"));
    artifacts.stage(&cargo, &build, &binary, &image).unwrap();
    assert_eq!(fs::read(&artifacts.staged[&image].copy).unwrap(), b"v3");
}
