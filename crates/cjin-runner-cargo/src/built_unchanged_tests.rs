use crate::{evidence_fixture::{evidence, with_cargo, RecordingRows}, listing_build::ListingBuild};
use cjin_rows::Row;
use std::{path::{Path, PathBuf}, sync::Arc, time::SystemTime};

#[test]
fn built_unchanged_forwards_build_evidence() {
    let source = RecordingRows::default();
    let evidence = evidence("/repo/target/generated");
    let rows = vec![Row::new("wt", "src/lib.rs", "before")];
    with_cargo(&source, |cargo| {
        let mut batch = ListingBuild::default();
        assert!(cargo.built_unchanged(&rows, SystemTime::UNIX_EPOCH, &mut batch, Some(&evidence)).is_ok());
        assert_eq!(batch.changed, None);
    });
    assert_eq!(*source.calls.lock().unwrap(), vec![(rows, SystemTime::UNIX_EPOCH, Some(evidence))]);
}

#[test]
fn verify_records_non_fresh_writer_before_missing_store_failure() {
    let source = RecordingRows::default();
    let image = PathBuf::from("/repo/target/harness");
    let unit = crate::compilation::Compilation {
        message: serde_json::Value::Null, package: "pkg".into(), image: image.clone(),
        hash: "hash".into(), fresh: false,
    };
    let trace = cjin_tracer::Traced {
        created: [PathBuf::from("/repo/target/new-generated")].into(), ..Default::default()
    };
    with_cargo(&source, |cargo| {
        cargo.build_evidence.lock().unwrap().record_images(
            std::slice::from_ref(&unit), &Arc::new(evidence("/repo/target/previous")),
        );
        let result = cargo.verify(Path::new("/repo"), &[unit], &trace, false, SystemTime::UNIX_EPOCH,
            &serde_json::Value::Null, &mut ListingBuild::default());
        assert_eq!(result.err().unwrap(), cjin_runner::StepFault::Run(cjin_runner::RunFault::Failed("no build store".into())));
        let held = cargo.build_evidence.lock().unwrap();
        assert_eq!(held.by_image[&image].as_ref(), &evidence("/repo/target/new-generated"));
        assert!(held.by_root.is_empty());
    });
}
